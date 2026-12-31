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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct __pthread_internal_list {
    #[offset(0)]
    #[byte_size(8)]
    pub __prev: Ptr<__pthread_internal_list>,
    #[offset(8)]
    #[byte_size(8)]
    pub __next: Ptr<__pthread_internal_list>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct __pthread_mutex_s {
    #[offset(0)]
    pub __lock: i32,
    #[offset(4)]
    pub __count: u32,
    #[offset(8)]
    pub __owner: i32,
    #[offset(12)]
    pub __nusers: u32,
    #[offset(16)]
    pub __kind: i32,
    #[offset(20)]
    pub __spins: i16,
    #[offset(22)]
    pub __elision: i16,
    #[offset(24)]
    #[byte_size(16)]
    pub __list: __pthread_internal_list,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std_exception {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_exception>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_variant_int__std_basic_string_char___ {}
impl std_equal_to_std_variant_int__std_basic_string_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
        b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ operator_eq_0(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
pub fn __invoke_1(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<i32>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<i32>)>(0)
                .call(LvalueRef::bind((args).clone()))
        });
        return;
    }
}
pub fn __invoke_2(f: RvalueRef<FnPtr<Generic>>, args: LvalueRef<Bad>) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        ({
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(LvalueRef<Bad>)>(1)
                .call(LvalueRef::bind((args).clone()))
        });
        return;
    }
}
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
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    args: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> Ptr<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    args: LvalueRef<std_variant_int__std_basic_string_char__>,
) -> Ptr<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    args: RvalueRef<std_variant_int__std_basic_string_char__>,
) -> Ptr<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_6(
    allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_7(
    __return: Ptr<CxxAllocator<std_variant_int__std_basic_string_char__>>,
    allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_8(
    a: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    b: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_9(
    a: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
    b: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_10(
    allocator: LvalueRef<CxxAllocator<std_variant_int__std_basic_string_char__>>,
    other: LvalueRef<CxxAllocator<std_variant_int__std_basic_string_char__>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_11(
    allocator: LvalueRef<CxxAllocator<std_variant_int__std_basic_string_char__>>,
    other: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__>>>,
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
        return (value as usize);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_variant_int__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_variant_hash_true__int__std_basic_string_char__,
}
impl Upcast<std___cpp2rust_variant_hash_true__int__std_basic_string_char__>
    for std_hash_std_variant_int__std_basic_string_char___
{
    fn upcast(
        __p: Ptr<std_hash_std_variant_int__std_basic_string_char___>,
    ) -> Ptr<std___cpp2rust_variant_hash_true__int__std_basic_string_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_hash_std_variant_int__std_basic_string_char___>
    for std___cpp2rust_variant_hash_true__int__std_basic_string_char__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_variant_hash_true__int__std_basic_string_char__>,
    ) -> Ptr<std_hash_std_variant_int__std_basic_string_char___> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_hash_std_variant_int__std_basic_string_char___>(offset_of_field!(
                std_hash_std_variant_int__std_basic_string_char___,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_runtime_error {
    fn upcast(__p: Ptr<std_runtime_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_runtime_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
        })
    }
}
impl Polymorphic for std_runtime_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_runtime_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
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
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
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
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std_error_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_error_category>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_error_category>),
    pub __destroy: fn(Ptr<std_error_category>),
    pub name: fn(LvalueRef<Const<std_error_category>>) -> Ptr<i8>,
    pub message: fn(LvalueRef<Const<std_error_category>>, Ptr<Vec<i8>>, i32),
    pub default_error_condition:
        fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9:
        fn(LvalueRef<Const<std_error_category>>, LvalueRef<Const<std_error_code>>, i32) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().name;
        __f(this)
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().message;
        __f(this, __a0, __a1)
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_8;
        __f(this, __a0, __a1)
    }
    pub fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for std_error_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_error_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_error_category {
    fn delete_virtual(__p: Ptr<std_error_category>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (this == (other));
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (this != (other));
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (this < (other));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_condition {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_condition {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_error_condition::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ generic_category_12() }).const_cast()),
            )
        });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.value_);
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.category_.clone()));
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_error_category::message_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                __return.clone(),
                this.with(|__s| __s.value_),
            )
        });
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) != 0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        {
            std_error_condition {
                value_: 0,
                category_: (({ generic_category_12() }).const_cast()),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_error_code {
    #[offset(0)]
    value_: i32,
    #[offset(8)]
    #[byte_size(8)]
    category_: Ptr<std_error_category>,
}
impl std_error_code {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_pointer();
        let category = category.const_cast();
        field!(this, value_).write(value);
        field!(this, category_).write((category).clone());
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_13() }).const_cast()),
            )
        });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.value_);
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.category_.clone()));
    }
    pub fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.const_cast();
        return ({
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                this.with(|__s| __s.value_),
            )
        });
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_error_category::message_virtual(
                LvalueRef::bind(this.with(|__s| __s.category_.clone())),
                __return.clone(),
                this.with(|__s| __s.value_),
            )
        });
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.value_) != 0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        {
            std_error_code {
                value_: 0,
                category_: (({ system_category_13() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_14(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_error_category::operator_eq(
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((a).clone())) }).const_cast(),
            ),
            LvalueRef::bind(
                ({ std_error_condition::category(LvalueRef::bind((b).clone())) }).const_cast(),
            ),
        )
    }) && ({ ({ std_error_condition::value(LvalueRef::bind((a).clone())) }) } == {
        ({ std_error_condition::value(LvalueRef::bind((b).clone())) })
    });
}
impl std_error_category {
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind((this).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_error_category {
    pub fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.const_cast();
        let condition = condition.const_cast();
        return {
            temporary!(__tmp_0: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(
                        ({
                            std_error_category::default_error_condition_virtual(
                                LvalueRef::bind(this.clone()),
                                code,
                            )
                        })
                    ))
                );
                operator_eq_14(
                    LvalueRef::bind(__tmp_0.as_pointer()),
                    LvalueRef::bind((condition).clone()),
                )
            })
        };
    }
}
impl std_error_category {
    pub fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.const_cast();
        let code = code.const_cast();
        return ({
            std_error_category::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind(
                    ({ std_error_code::category(LvalueRef::bind((code).clone())) }).const_cast(),
                ),
            )
        }) && ({ ({ std_error_code::value(LvalueRef::bind((code).clone())) }) } == {
            condition
        });
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_generic_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_generic_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                    offset_of_field!(std___cpp2rust_generic_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_generic_category>(
                        offset_of_field!(std___cpp2rust_generic_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std_error_category::default_error_condition(LvalueRef::bind(__this.const_cast()), __a0)
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_generic_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_generic_category {
    fn upcast(__p: Ptr<std___cpp2rust_generic_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_generic_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_generic_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_generic_category>(offset_of_field!(
                std___cpp2rust_generic_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_generic_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_generic_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_generic_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_generic_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"generic");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror((code))).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_system_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_system_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                    offset_of_field!(std___cpp2rust_system_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_system_category>(
                        offset_of_field!(std___cpp2rust_system_category, __base),
                    ),
                ),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| {
            std_error_category::equivalent_8(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        equivalent_9: |__this, __a0, __a1| {
            std_error_category::equivalent_9(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
    };
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_system_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: Ptr<Vec<i8>>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std_error_category> for std___cpp2rust_system_category {
    fn upcast(__p: Ptr<std___cpp2rust_system_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_system_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_system_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_system_category>(offset_of_field!(
                std___cpp2rust_system_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_system_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_system_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_system_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_system_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"system");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (libcc2rs::c_strerror((code))).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.const_cast();
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind(({ generic_category_12() }).const_cast()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub fn generic_category_12() -> LvalueRef<Const<std_error_category>> {
    let _ = category_15.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_15.with(|v| v.as_pointer()), __base));
}
pub fn system_category_13() -> LvalueRef<Const<std_error_category>> {
    let _ = category_16.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_16.with(|v| v.as_pointer()), __base));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_system_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_runtime_error,
    #[offset(40)]
    #[byte_size(16)]
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base));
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
impl Upcast<std_runtime_error> for std_system_error {
    fn upcast(__p: Ptr<std_system_error>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_system_error> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<std_system_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_system_error {
    fn upcast(__p: Ptr<std_system_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_system_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_system_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
        })
    }
}
impl Polymorphic for std_system_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_system_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_system_error {
    fn delete_virtual(__p: Ptr<std_system_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub fn constructor_1(this: Ptr<Self>, code: std_error_code) {
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_1,
                    ({
                        std_error_code::message(
                            LvalueRef::bind(code.as_pointer()),
                            __tmp_1.as_pointer(),
                        )
                    })
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_2 = Rc::new(RefCell::new({
                        let mut __s = ({
                            let mut r = ({ (*what.upgrade().deref()).clone() });
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        });
                        __s.append_chars(
                            (*temporary!(
                                __tmp_3,
                                ({
                                    std_error_code::message(
                                        LvalueRef::bind(code.as_pointer()),
                                        __tmp_3.as_pointer(),
                                    )
                                })
                            )
                            .upgrade()
                            .deref())
                            .chars(),
                        );
                        __s
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.const_cast();
        std_system_error::constructor_1(this.clone(), {
            let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_code::constructor_2(
                __v.as_pointer(),
                value,
                LvalueRef::bind((category).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<i8>>>,
    ) {
        let category = category.const_cast();
        let what = what.const_cast();
        std_system_error::constructor_2(
            this.clone(),
            {
                let __v: Value<std_error_code> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_code::constructor_2(
                    __v.as_pointer(),
                    value,
                    LvalueRef::bind((category).clone()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((what).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: Ptr<i8>,
    ) {
        let category = category.const_cast();
        {
            temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                {
                    let __v: Value<std_error_code> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_error_code::constructor_2(
                        __v.as_pointer(),
                        value,
                        LvalueRef::bind((category).clone()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                LvalueRef::bind(temporary!(
                    __tmp_5 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_8(this: Ptr<Self>, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_4(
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
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write(_a0.with(|__s| __s.code_.clone()));
    }
    pub fn constructor_9(this: Ptr<Self>, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_5(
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
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
libcc2rs::shared_static!(
    static category_15: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_15.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_16: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_16.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn __cpp2rust_check_thread_17(mut error: i32) {
    if (error != 0) {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_12() }).const_cast()),
                );
                __p
            },
            "system_error",
            [
                ("St12system_error", |__p| Box::new(__p)),
                ("St13runtime_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_mutex {
    #[offset(0)]
    #[byte_size(40)]
    mutex_: PthreadMutex,
}
impl std_mutex {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, mutex_).write(Default::default());
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_check_thread_17(libcc2rs::c_pthread_mutex_lock((field_ptr!(this, mutex_))))
        });
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return (libcc2rs::c_pthread_mutex_trylock((field_ptr!(this, mutex_))) == 0);
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_unlock((field_ptr!(this, mutex_)));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadMutex> {
        let this = this.as_pointer();
        return (field_ptr!(this, mutex_));
    }
}
impl Destructible for std_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_destroy((field_ptr!(this, mutex_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___ {}
impl std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___ {
    pub fn key(
        value: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) -> LvalueRef<Const<std_variant_int__std_basic_string_char__>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<std_variant_int__std_basic_string_char__>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<std_variant_int__std_basic_string_char__>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<std_variant_int__std_basic_string_char__> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_6 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>::null() , __allocator_ : Ptr::<CxxAllocator<std_variant_int__std_basic_string_char__>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char_____ { position : <std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_variant_int__std_basic_string_char_____std_variant_int__std_basic_string_char____std_allocator_std_variant_int__std_basic_string_char____ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        args: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_variant_int__std_basic_string_char__::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        args: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_variant_int__std_basic_string_char__::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
impl std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    pub fn constructor_1_3(
        this: Ptr<Self>,
        args: RvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        std_variant_int__std_basic_string_char__::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind((args).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(24)]
    pub value: std_variant_int__std_basic_string_char__,
}
impl Upcast<std___cpp2rust_hash_link>
    for std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___
{
    fn upcast(
        __p: Ptr<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>
    for std___cpp2rust_hash_link
{
    fn downcast(
        __p: Ptr<std___cpp2rust_hash_link>,
    ) -> Ptr<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>(
                offset_of_field!(
                    std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, code).write(_a0.with(|__s| __s.code));
        std_variant_int__std_basic_string_char__::constructor_2(
            field_ptr!(this, value),
            LvalueRef::bind(field_ptr!(_a0, value)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        std_variant_int__std_basic_string_char__::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
pub fn __cpp2rust_next_bucket_count_18(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_19.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_20.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n)
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if (first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize)))
    {
        (({
            let __idx0 = (first) as usize;
            primes_20.with(|rc| rc.borrow()[__idx0])
        }) as usize)
    } else {
        (n | 1_usize)
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_variant_int__std_basic_string_char__>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_>
    {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    type DifferenceType = isize;
    type ValueType = std_variant_int__std_basic_string_char__;
    type Pointer = Ptr<std_variant_int__std_basic_string_char__>;
    type Reference = LvalueRef<Const<std_variant_int__std_basic_string_char__>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
pub fn operator_ne_21(
    a: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_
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
    hash_: std_hash_std_variant_int__std_basic_string_char___,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_variant_int__std_basic_string_char___,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<std_variant_int__std_basic_string_char__>,
}
impl std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<std_variant_int__std_basic_string_char__> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_variant_int__std_basic_string_char___ >>, equal: LvalueRef<Const<std_equal_to_std_variant_int__std_basic_string_char___ >>, allocator: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__insert_all_72_const_class_std_variant_int__class_std_basic_string_char____ptr ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , buckets , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_7 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn insert_35 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_>, Value<bool>) > , value: LvalueRef<Const<std_variant_int__std_basic_string_char__ >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize = ( { std___cpp2rust_variant_hash_true__int__std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , hash_) , __base) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > = ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__find_82_class_std_variant_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__new_69_const_class_std_variant_int__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_6: Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_6 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_21 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) } ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__new_69_class_std_variant_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_variant_int__std_basic_string_char__ >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_18 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std___cpp2rust_variant_hash_true__int__std_basic_string_char__ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , hash_) , __base) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > = ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__find_82_class_std_variant_int__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > = ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__new_69_class_std_variant_int__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_69_const_class_std_variant_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<std_variant_int__std_basic_string_char__ >>, ) -> Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_69_class_std_variant_int__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<std_variant_int__std_basic_string_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_69_class_std_variant_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<std_variant_int__std_basic_string_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __insert_all_72_const_class_std_variant_int__class_std_basic_string_char____ptr ( this: LvalueRef<Self> , mut first : Ptr< std_variant_int__std_basic_string_char__ > , mut last : Ptr< std_variant_int__std_basic_string_char__ > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::insert_35 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
} ;
first . prefix_inc () ;
} } fn __find_82_class_std_variant_int__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_variant_int__std_basic_string_char__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>(offset_of_field!(std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_variant_int__std_basic_string_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_variant_int__std_basic_string_char___>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
libcc2rs::shared_static!(
    static small_19: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
libcc2rs::shared_static!(
    static primes_20: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_> for std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ {  fn upcast(__p: Ptr< std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ > ) -> Ptr< std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____> for std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_ > ) -> Ptr< std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____>(offset_of_field!(std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____, __base))) } }
impl std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<std_variant_int__std_basic_string_char__> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_std_variant_int__std_basic_string_char___ >>, __a3: LvalueRef<Const<std_equal_to_std_variant_int__std_basic_string_char___ >>, __a4: LvalueRef<Const<CxxAllocator<std_variant_int__std_basic_string_char__> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_variant_access {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_variant_access {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_variant_access>(c"St18bad_variant_access"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_variant_access>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_variant_access::what(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std_bad_variant_access>(offset_of_field!(
                    std_bad_variant_access,
                    __base
                )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_variant_access>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_exception> for std_bad_variant_access {
    fn upcast(__p: Ptr<std_bad_variant_access>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_variant_access> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_variant_access> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_variant_access>(offset_of_field!(
                std_bad_variant_access,
                __base
            ))
        })
    }
}
impl Polymorphic for std_bad_variant_access {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_variant_access>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std_bad_variant_access {
    fn delete_virtual(__p: Ptr<std_bad_variant_access>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_variant_access {
    fn destroy_virtual(this: LvalueRef<std_bad_variant_access>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_variant_access {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::get: wrong index for variant");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_variant_access>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_variant_access>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_variant_access::__VTABLE_0));
    }
}
libcc2rs::shared_static!(
    pub static variant_npos_22: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_monostate {}
pub fn operator_le_23(mut _a0: std_monostate, mut _a1: std_monostate) -> bool {
    return true;
}
impl std_variant_int__T_ {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let value = value.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__T_>::default());
        field!(this, index_).write((0_u64 as usize));
        ({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc((value.read())));
    }
}
impl std_variant_int__T_ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<T>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let value = value.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__T_>::default());
        field!(this, index_).write((1_u64 as usize));
        let __rhs = {
            let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
            T::constructor_3(__p.clone(), RvalueRef::bind((value).clone()));
            __p
        };
        ({
            __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(__rhs);
    }
}
libcc2rs::shared_static!(
    static __copies_26: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_29: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_32: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_35: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_int__T_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__int__T_,
    #[offset(16)]
    index_: usize,
}
impl std_variant_int__T_ {
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_variant_int__T_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__T_>::default());
        field!(this, index_).write(other.with(|__s| __s.index_));
        ({
            std_variant_int__T_::__move_22_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ this.with(|__s| __s.index_) } == { other.with(|__s| __s.index_) }) {
            ({
                std_variant_int__T_::__swap_26_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        } else {
            object!(
                moved,
                std_variant_int__T_::constructor_3(RvalueRef::bind((other).clone()))
            );
            ({ std_variant_int__T_::__destroy_20_0(LvalueRef::bind((other).clone())) });
            ({
                std_variant_int__T_::__move_22_0(
                    LvalueRef::bind((other).clone()),
                    LvalueRef::bind((this).clone()),
                )
            });
            field!(other, index_).write(this.with(|__s| __s.index_));
            ({ std_variant_int__T_::__destroy_20_0(LvalueRef::bind(this.clone())) });
            ({
                std_variant_int__T_::__move_22_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(moved.as_pointer()),
                )
            });
            field!(this, index_).write({ (*moved.borrow()).index_ });
        }
    }
    pub fn operator_assign_12_struct_T_0_1_0(
        this: LvalueRef<Self>,
        value: RvalueRef<T>,
    ) -> LvalueRef<std_variant_int__T_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
            assign!(
                *(({
                    __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read()) = RvalueRef(value)
            );
        } else {
            ({
                std_variant_int__T_::emplace_13_1_struct_T_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_12_const_char__ref_arr2arr_0_1_0(
        this: LvalueRef<Self>,
        value: Ptr<i8>,
    ) -> LvalueRef<std_variant_int__T_> {
        let this = this.as_pointer();
        if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
            {
                temporary!(__tmp_7: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_7,
                        T::constructor_1(__tmp_7.as_pointer(), (value).clone())
                    );
                    assign!(
                        *(({
                            __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                                field_ptr!(this, __all),
                                __base
                            )))
                        })
                        .as_pointer()
                        .read()) = RvalueRef(__tmp_7)
                    )
                })
            };
        } else {
            {
                temporary!(__tmp_8: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_8,
                        T::constructor_1(__tmp_8.as_pointer(), (value).clone())
                    );
                    std_variant_int__T_::emplace_13_1_struct_T_0(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind(__tmp_8.as_pointer()),
                    )
                })
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_13_1_const_char__ref_arr2arr_0(
        this: LvalueRef<Self>,
        args: Ptr<i8>,
    ) -> LvalueRef<T> {
        let this = this.as_pointer();
        ({ std_variant_int__T_::__destroy_20_0(LvalueRef::bind(this.clone())) });
        let __rhs = {
            let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
            T::constructor_1(__p.clone(), (args).clone());
            __p
        };
        ({
            __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(__rhs);
        field!(this, index_).write((1_u64 as usize));
        return LvalueRef::bind(
            (({
                __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __all),
                    __base
                )))
            })
            .as_pointer()
            .read()),
        );
    }
    pub fn emplace_13_0_int_ref_0(this: LvalueRef<Self>, args: LvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({ std_variant_int__T_::__destroy_20_0(LvalueRef::bind(this.clone())) });
        ({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc((args.read())));
        field!(this, index_).write((0_u64 as usize));
        return LvalueRef::bind(
            (({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(this, __all))) })
                .as_pointer()
                .read()),
        );
    }
    pub fn emplace_13_1_struct_T_0(this: LvalueRef<Self>, args: RvalueRef<T>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({ std_variant_int__T_::__destroy_20_0(LvalueRef::bind(this.clone())) });
        let __rhs = {
            let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
            T::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
        ({
            __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(__rhs);
        field!(this, index_).write((1_u64 as usize));
        return LvalueRef::bind(
            (({
                __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __all),
                    __base
                )))
            })
            .as_pointer()
            .read()),
        );
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<i32>::null());
            } else {
                ({ std_variant_int__T_::__destroy_20_1(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                {
                    let __p = (({
                        __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read());
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ({
                    __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<T>::null());
            } else {
                ({ std_variant_int__T_::__destroy_20_2(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
    fn __move_22_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    ((({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .read()),
                );
                ({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(__rhs);
            } else {
                ({
                    std_variant_int__T_::__move_22_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (1_u64 as usize)) {
                let __rhs = {
                    let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
                    T::constructor_3(
                        __p.clone(),
                        RvalueRef::bind(
                            (({
                                __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __all),
                                    __base
                                )))
                            })
                            .as_pointer()
                            .read()),
                        ),
                    );
                    __p
                };
                ({
                    __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                ({
                    std_variant_int__T_::__move_22_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __emplace_copy_23_0(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__T_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) != (0_u64 as usize)) {
                ({
                    std_variant_int__T_::__emplace_copy_23_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            } else {
                ({
                    std_variant_int__T_::emplace_13_0_int_ref_0(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_38(LvalueRef::bind(field_ptr!(other, __all)))
                            }),
                        ),
                    )
                });
            }
        }
    }
    fn __emplace_copy_23_1(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__T_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) != (1_u64 as usize)) {
                ({
                    std_variant_int__T_::__emplace_copy_23_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            } else {
                {
                    temporary!(__tmp_9: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_9,
                            T::constructor_2(
                                __tmp_9.as_pointer(),
                                LvalueRef::bind(
                                    ({
                                        __cpp2rust_alternative_39(LvalueRef::bind(field_ptr!(
                                            field_ptr!(other, __all),
                                            __base
                                        )))
                                    })
                                )
                            )
                        );
                        std_variant_int__T_::emplace_13_1_struct_T_0(
                            LvalueRef::bind(this.clone()),
                            RvalueRef::bind(__tmp_9.as_pointer()),
                        )
                    })
                };
            }
        }
    }
    fn __emplace_copy_23_2(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__T_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            ({ std_variant_int__T_::__destroy_20_0(LvalueRef::bind(this.clone())) });
        }
    }
    fn __assign_24_0(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__T_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs =
                    (({ __cpp2rust_alternative_38(LvalueRef::bind(field_ptr!(other, __all))) })
                        .read());
                (({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .write(__rhs);
            } else {
                ({
                    std_variant_int__T_::__assign_24_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __assign_24_1(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__T_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                assign!(
                    *(({
                        __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read()) = *({
                        __cpp2rust_alternative_39(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                );
            } else {
                ({
                    std_variant_int__T_::__assign_24_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __assign_24_2(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__T_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __assign_moved_25_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs =
                    ((({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .read());
                (({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .write(__rhs);
            } else {
                ({
                    std_variant_int__T_::__assign_moved_25_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __assign_moved_25_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                assign!(
                    *(({
                        __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read()) = RvalueRef(
                        *(({
                            __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                                field_ptr!(other, __all),
                                __base
                            )))
                        })
                        .as_pointer()
                        .read())
                    )
                );
            } else {
                ({
                    std_variant_int__T_::__assign_moved_25_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __assign_moved_25_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __swap_26_0(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                swap(
                    (({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(this, __all))) })
                        .as_pointer()
                        .read())
                    .bind_lvalue(),
                    (({ __cpp2rust_alternative_24(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .bind_lvalue(),
                );
            } else {
                ({
                    std_variant_int__T_::__swap_26_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __swap_26_1(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                swap(
                    (({
                        __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .bind_lvalue(),
                    (({
                        __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .bind_lvalue(),
                );
            } else {
                ({
                    std_variant_int__T_::__swap_26_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __swap_26_2(this: LvalueRef<Self>, other: LvalueRef<std_variant_int__T_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl Destructible for std_variant_int__T_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({ std_variant_int__T_::__destroy_20_0(LvalueRef::bind(this.clone())) });
    }
}
impl CopyAssignable for std_variant_int__T_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__T_>>,
    ) -> LvalueRef<std_variant_int__T_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if ({ this.with(|__s| __s.index_) } == { other.with(|__s| __s.index_) }) {
            ({
                std_variant_int__T_::__assign_24_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        } else {
            ({
                std_variant_int__T_::__emplace_copy_23_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_variant_int__T_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_int__T_>,
    ) -> LvalueRef<std_variant_int__T_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ this.with(|__s| __s.index_) } == { other.with(|__s| __s.index_) }) {
            ({
                std_variant_int__T_::__assign_moved_25_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        } else {
            ({ std_variant_int__T_::__destroy_20_0(LvalueRef::bind(this.clone())) });
            ({
                std_variant_int__T_::__move_22_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
            field!(this, index_).write(other.with(|__s| __s.index_));
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_variant_int__Bad_ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__Bad_>::default());
        field!(this, index_).write(0_usize);
        ({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc(0_i32));
    }
}
libcc2rs::shared_static!(
    static __copies_41: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_43: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_45: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_47: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_int__Bad_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__int__Bad_,
    #[offset(16)]
    index_: usize,
}
impl std_variant_int__Bad_ {
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_variant_int__Bad_>>) {
        let other = other.const_cast();
        field!(this, __all).write(<std___cpp2rust_alternatives_0__int__Bad_>::default());
        field!(this, index_).write(other.with(|__s| __s.index_));
        ({
            std_variant_int__Bad_::__copy_21_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.index_) == (18446744073709551615 as usize));
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    pub fn operator_assign_12_int_0_0_0(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_variant_int__Bad_> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
            (({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(this, __all))) })
                .as_pointer()
                .read())
            .write((value.read()));
        } else {
            ({
                std_variant_int__Bad_::emplace_13_0_int_0(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn emplace_13_1_int_0(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<Bad> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({ std_variant_int__Bad_::__destroy_20_0(LvalueRef::bind(this.clone())) });
        let __rhs = {
            let __p = Ptr::alloc(<Bad as ZeroInitialization>::zero_init());
            Bad::constructor_2(__p.clone(), (args.read()));
            __p
        };
        ({
            __cpp2rust_alternative_49(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(__rhs);
        field!(this, index_).write((1_u64 as usize));
        return LvalueRef::bind(
            (({
                __cpp2rust_alternative_49(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __all),
                    __base
                )))
            })
            .as_pointer()
            .read()),
        );
    }
    pub fn emplace_13_0_int_0(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({ std_variant_int__Bad_::__destroy_20_0(LvalueRef::bind(this.clone())) });
        ({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc((args.read())));
        field!(this, index_).write((0_u64 as usize));
        return LvalueRef::bind(
            (({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(this, __all))) })
                .as_pointer()
                .read()),
        );
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<i32>::null());
            } else {
                ({ std_variant_int__Bad_::__destroy_20_1(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({
                    __cpp2rust_alternative_49(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read())
                .delete();
                ({
                    __cpp2rust_alternative_49(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<Bad>::null());
            } else {
                ({ std_variant_int__Bad_::__destroy_20_2(LvalueRef::bind(this.clone())) });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
    fn __copy_21_0(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Bad_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (({ __cpp2rust_alternative_50(LvalueRef::bind(field_ptr!(other, __all))) })
                        .read()),
                );
                ({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(__rhs);
            } else {
                ({
                    std_variant_int__Bad_::__copy_21_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __copy_21_1(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Bad_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) == (1_u64 as usize)) {
                let __rhs = {
                    let __p = Ptr::alloc(<Bad as ZeroInitialization>::zero_init());
                    Bad::constructor_3(
                        __p.clone(),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_51(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __all),
                                    __base
                                )))
                            }),
                        ),
                    );
                    __p
                };
                ({
                    __cpp2rust_alternative_49(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                ({
                    std_variant_int__Bad_::__copy_21_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __copy_21_2(this: LvalueRef<Self>, other: LvalueRef<Const<std_variant_int__Bad_>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
}
impl Destructible for std_variant_int__Bad_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({ std_variant_int__Bad_::__destroy_20_0(LvalueRef::bind(this.clone())) });
    }
}
impl std_variant_int__std_basic_string_char__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        field!(this, __all)
            .write(<std___cpp2rust_alternatives_0__int__std_basic_string_char__>::default());
        field!(this, index_).write(0_usize);
        ({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc(0_i32));
    }
}
impl std_variant_int__std_basic_string_char__ {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<i32>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let value = value.as_pointer();
        field!(this, __all)
            .write(<std___cpp2rust_alternatives_0__int__std_basic_string_char__>::default());
        field!(this, index_).write((0_u64 as usize));
        ({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc((value.read())));
    }
}
impl std_variant_int__std_basic_string_char__ {
    pub fn constructor_4_3(this: Ptr<Self>, value: Ptr<i8>) {
        field!(this, __all)
            .write(<std___cpp2rust_alternatives_0__int__std_basic_string_char__>::default());
        field!(this, index_).write((1_u64 as usize));
        ({
            __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(Ptr::alloc({
            let mut __bytes = (value).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
    }
}
impl std_variant_int__std_basic_string_char__ {
    pub fn constructor_4_4(this: Ptr<Self>, value: Ptr<i8>) {
        field!(this, __all)
            .write(<std___cpp2rust_alternatives_0__int__std_basic_string_char__>::default());
        field!(this, index_).write((1_u64 as usize));
        ({
            __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(Ptr::alloc({
            let mut __bytes = (value).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
    }
}
libcc2rs::shared_static!(
    static __copies_54: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_56: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_58: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_60: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_int__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__int__std_basic_string_char__,
    #[offset(16)]
    index_: usize,
}
impl std_variant_int__std_basic_string_char__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let other = other.const_cast();
        field!(this, __all)
            .write(<std___cpp2rust_alternatives_0__int__std_basic_string_char__>::default());
        field!(this, index_).write(other.with(|__s| __s.index_));
        ({
            std_variant_int__std_basic_string_char__::__copy_21_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, __all)
            .write(<std___cpp2rust_alternatives_0__int__std_basic_string_char__>::default());
        field!(this, index_).write(other.with(|__s| __s.index_));
        ({
            std_variant_int__std_basic_string_char__::__move_22_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
    pub fn valueless_by_exception(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.index_) == (18446744073709551615 as usize));
    }
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    pub fn emplace_13_0_int_ref_0(this: LvalueRef<Self>, args: LvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_variant_int__std_basic_string_char__::__destroy_20_0(LvalueRef::bind(this.clone()))
        });
        ({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc((args.read())));
        field!(this, index_).write((0_u64 as usize));
        return LvalueRef::bind(
            (({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
                .as_pointer()
                .read()),
        );
    }
    pub fn emplace_13_1_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_variant_int__std_basic_string_char__::__destroy_20_0(LvalueRef::bind(this.clone()))
        });
        ({
            __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(Ptr::alloc(
            args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        ));
        field!(this, index_).write((1_u64 as usize));
        return LvalueRef::bind(
            (({
                __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __all),
                    __base
                )))
            })
            .as_pointer()
            .read()),
        );
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<i32>::null());
            } else {
                ({
                    std_variant_int__std_basic_string_char__::__destroy_20_1(LvalueRef::bind(
                        this.clone(),
                    ))
                });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                {
                    let __p = (({
                        __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read());
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ({
                    __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<Vec<i8>>::null());
            } else {
                ({
                    std_variant_int__std_basic_string_char__::__destroy_20_2(LvalueRef::bind(
                        this.clone(),
                    ))
                });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
    fn __copy_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (({ __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(other, __all))) })
                        .read()),
                );
                ({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char__::__copy_21_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __copy_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) == (1_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (*({
                        __cpp2rust_alternative_63(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                    .upgrade()
                    .deref())
                    .clone(),
                );
                ({
                    __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char__::__copy_21_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __copy_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __move_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    ((({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .read()),
                );
                ({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char__::__move_22_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (other.with(|__s| __s.index_) == (1_u64 as usize)) {
                let __rhs = Ptr::alloc(
                    (({
                        __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read())
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
                ({
                    __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char__::__move_22_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __move_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __emplace_copy_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) != (0_u64 as usize)) {
                ({
                    std_variant_int__std_basic_string_char__::__emplace_copy_23_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            } else {
                ({
                    std_variant_int__std_basic_string_char__::emplace_13_0_int_ref_0(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(other, __all)))
                            }),
                        ),
                    )
                });
            }
        }
    }
    fn __emplace_copy_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (other.with(|__s| __s.index_) != (1_u64 as usize)) {
                ({
                    std_variant_int__std_basic_string_char__::__emplace_copy_23_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            } else {
                {
                    temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_10 = Rc::new(RefCell::new(
                                (*({
                                    __cpp2rust_alternative_63(LvalueRef::bind(field_ptr!(
                                        field_ptr!(other, __all),
                                        __base
                                    )))
                                })
                                .upgrade()
                                .deref())
                                .clone()
                            ))
                        );
                        std_variant_int__std_basic_string_char__::emplace_13_1_class_std_basic_string_char__0 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , )
                    })
                };
            }
        }
    }
    fn __emplace_copy_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            ({
                std_variant_int__std_basic_string_char__::__destroy_20_0(LvalueRef::bind(
                    this.clone(),
                ))
            });
        }
    }
    fn __assign_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs =
                    (({ __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(other, __all))) })
                        .read());
                (({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char__::__assign_24_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __assign_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                match (
                    (({
                        __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read()),
                    ({
                        __cpp2rust_alternative_63(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    }),
                ) {
                    (__tmp_11, __tmp_12) => {
                        __tmp_11.write(({ (*__tmp_12.upgrade().deref()).clone() }));
                    }
                };
            } else {
                ({
                    std_variant_int__std_basic_string_char__::__assign_24_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __assign_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __assign_moved_25_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                let __rhs =
                    ((({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(other, __all))) })
                        .as_pointer()
                        .read())
                    .read());
                (({ __cpp2rust_alternative_52(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .write(__rhs);
            } else {
                ({
                    std_variant_int__std_basic_string_char__::__assign_moved_25_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __assign_moved_25_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                match (
                    (({
                        __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read()),
                    (({
                        __cpp2rust_alternative_53(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read()),
                ) {
                    (__tmp_13, __tmp_14) => {
                        __tmp_13.write(__tmp_14.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                    }
                };
            } else {
                ({
                    std_variant_int__std_basic_string_char__::__assign_moved_25_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
    }
    fn __assign_moved_25_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl Destructible for std_variant_int__std_basic_string_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_variant_int__std_basic_string_char__::__destroy_20_0(LvalueRef::bind(this.clone()))
        });
    }
}
impl CopyAssignable for std_variant_int__std_basic_string_char__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if ({ this.with(|__s| __s.index_) } == { other.with(|__s| __s.index_) }) {
            ({
                std_variant_int__std_basic_string_char__::__assign_24_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        } else {
            ({
                std_variant_int__std_basic_string_char__::__emplace_copy_23_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_variant_int__std_basic_string_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_int__std_basic_string_char__>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ this.with(|__s| __s.index_) } == { other.with(|__s| __s.index_) }) {
            ({
                std_variant_int__std_basic_string_char__::__assign_moved_25_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        } else {
            ({
                std_variant_int__std_basic_string_char__::__destroy_20_0(LvalueRef::bind(
                    this.clone(),
                ))
            });
            ({
                std_variant_int__std_basic_string_char__::__move_22_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
            field!(this, index_).write(other.with(|__s| __s.index_));
        }
        return LvalueRef::bind((this).clone());
    }
}
libcc2rs::shared_static!(
    static __copies_64: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_66: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_68: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_70: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_bool__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__bool__std_basic_string_char__,
    #[offset(16)]
    index_: usize,
}
impl std_variant_bool__std_basic_string_char__ {}
impl std_variant_std_vector_int__std_allocator_int____int_ {
    pub fn constructor_8_1(
        this: Ptr<Self>,
        _a0: Tag<()>,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) {
        let list = list.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        field!(this, __all).write(
            <std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_>::default(),
        );
        field!(this, index_).write((0_u64 as usize));
        ({ __cpp2rust_alternative_72(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write({
                let __p = Ptr::alloc(<CxxVector<i32> as ZeroInitialization>::zero_init());
                CxxVector::construct(
                    (__p.clone()),
                    (
                        ((Rc::new(RefCell::new((*list.upgrade().deref()).clone()))).as_pointer())
                            .bind_parameter_object(),
                    ),
                );
                __p
            });
    }
}
libcc2rs::shared_static!(
    static __copies_73: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_75: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_77: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_79: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_variant_std_vector_int__std_allocator_int____int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_,
    #[offset(16)]
    index_: usize,
}
impl std_variant_std_vector_int__std_allocator_int____int_ {
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    pub fn emplace_14_0_int_class_std_allocator_int__0(
        this: LvalueRef<Self>,
        list: ParameterObject<CxxInitializerList<i32>>,
        args: RvalueRef<CxxAllocator<i32>>,
    ) -> LvalueRef<CxxVector<i32>> {
        let list = list.as_pointer();
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_variant_std_vector_int__std_allocator_int____int_::__destroy_20_0(LvalueRef::bind(
                this.clone(),
            ))
        });
        ({ __cpp2rust_alternative_72(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write({
                let __p = Ptr::alloc(<CxxVector<i32> as ZeroInitialization>::zero_init());
                CxxVector::construct(
                    (__p.clone()),
                    (
                        ((Rc::new(RefCell::new((*list.upgrade().deref()).clone()))).as_pointer())
                            .bind_parameter_object(),
                    ),
                );
                __p
            });
        field!(this, index_).write((0_u64 as usize));
        return LvalueRef::bind(
            (({ __cpp2rust_alternative_72(LvalueRef::bind(field_ptr!(this, __all))) })
                .as_pointer()
                .read()),
        );
    }
    pub fn emplace_16_class_std_vector_int__int_class_std_allocator_int__0(
        this: LvalueRef<Self>,
        list: ParameterObject<CxxInitializerList<i32>>,
        args: RvalueRef<CxxAllocator<i32>>,
    ) -> LvalueRef<CxxVector<i32>> {
        let list = list.as_pointer();
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            temporary!(__tmp_15: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return LvalueRef ::bind ( (( { temporary!(__tmp_15 = Rc::new(RefCell::new(((*list.upgrade().deref()) ).clone() ))); std_variant_std_vector_int__std_allocator_int____int_::emplace_14_0_int_class_std_allocator_int__0 ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_15.as_pointer()) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ).as_pointer() );
        };
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                {
                    let __p =
                        (({ __cpp2rust_alternative_72(LvalueRef::bind(field_ptr!(this, __all))) })
                            .as_pointer()
                            .read());
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ({ __cpp2rust_alternative_72(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<CxxVector<i32>>::null());
            } else {
                ({
                    std_variant_std_vector_int__std_allocator_int____int_::__destroy_20_1(
                        LvalueRef::bind(this.clone()),
                    )
                });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({
                    __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .read())
                .delete();
                ({
                    __cpp2rust_alternative_81(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<i32>::null());
            } else {
                ({
                    std_variant_std_vector_int__std_allocator_int____int_::__destroy_20_2(
                        LvalueRef::bind(this.clone()),
                    )
                });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std_variant_std_vector_int__std_allocator_int____int_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_variant_std_vector_int__std_allocator_int____int_::__destroy_20_0(LvalueRef::bind(
                this.clone(),
            ))
        });
    }
}
impl std_variant_std_monostate__std_mutex_ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        field!(this, __all)
            .write(<std___cpp2rust_alternatives_0__std_monostate__std_mutex_>::default());
        field!(this, index_).write(0_usize);
        ({ __cpp2rust_alternative_82(LvalueRef::bind(field_ptr!(this, __all))) })
            .as_pointer()
            .write(Ptr::alloc(<std_monostate>::default()));
    }
}
libcc2rs::shared_static!(
    static __copies_83: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
libcc2rs::shared_static!(
    static __moves_86: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
libcc2rs::shared_static!(
    static __copy_assigns_89: Value<bool> = Rc::new(RefCell::new((false) && ((true) && (false))));
);
libcc2rs::shared_static!(
    static __move_assigns_92: Value<bool> = Rc::new(RefCell::new((false) && ((true) && (false))));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std_variant_std_monostate__std_mutex_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __all: std___cpp2rust_alternatives_0__std_monostate__std_mutex_,
    #[offset(16)]
    index_: usize,
}
impl std_variant_std_monostate__std_mutex_ {
    pub fn index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.index_);
    }
    pub fn emplace_13_1_0(this: LvalueRef<Self>) -> LvalueRef<std_mutex> {
        let this = this.as_pointer();
        ({ std_variant_std_monostate__std_mutex_::__destroy_20_0(LvalueRef::bind(this.clone())) });
        let __rhs = {
            let __p = Ptr::alloc(<std_mutex as ZeroInitialization>::zero_init());
            std_mutex::constructor_1(__p.clone());
            __p
        };
        ({
            __cpp2rust_alternative_95(LvalueRef::bind(field_ptr!(field_ptr!(this, __all), __base)))
        })
        .as_pointer()
        .write(__rhs);
        field!(this, index_).write((1_u64 as usize));
        return LvalueRef::bind(
            (({
                __cpp2rust_alternative_95(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __all),
                    __base
                )))
            })
            .as_pointer()
            .read()),
        );
    }
    pub fn emplace_15_class_std_mutex_0(this: LvalueRef<Self>) -> LvalueRef<std_mutex> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_variant_std_monostate__std_mutex_::emplace_13_1_0(LvalueRef::bind(this.clone()))
            })
            .as_pointer(),
        );
    }
    fn __destroy_20_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (0_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                (({ __cpp2rust_alternative_82(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .read())
                .delete();
                ({ __cpp2rust_alternative_82(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer()
                    .write(Ptr::<std_monostate>::null());
            } else {
                ({
                    std_variant_std_monostate__std_mutex_::__destroy_20_1(LvalueRef::bind(
                        this.clone(),
                    ))
                });
            }
        }
    }
    fn __destroy_20_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (this.with(|__s| __s.index_) == (1_u64 as usize)) {
                field!(this, index_).write((18446744073709551615 as usize));
                {
                    let __p = (({
                        __cpp2rust_alternative_95(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __all),
                            __base
                        )))
                    })
                    .as_pointer()
                    .read());
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ({
                    __cpp2rust_alternative_95(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __all),
                        __base
                    )))
                })
                .as_pointer()
                .write(Ptr::<std_mutex>::null());
            } else {
                ({
                    std_variant_std_monostate__std_mutex_::__destroy_20_2(LvalueRef::bind(
                        this.clone(),
                    ))
                });
            }
        }
    }
    fn __destroy_20_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std_variant_std_monostate__std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({ std_variant_std_monostate__std_mutex_::__destroy_20_0(LvalueRef::bind(this.clone())) });
    }
}
libcc2rs::shared_static!(
    pub static variant_size_v_96: Value<usize> = Rc::new(RefCell::new(((2 as u64) as usize)));
);
libcc2rs::shared_static!(
    pub static variant_size_v_98: Value<usize> = Rc::new(RefCell::new(((2 as u64) as usize)));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_count_99: Value<usize> = Rc::new(RefCell::new(
        ((true as usize) as usize)
            .wrapping_add((((false as usize) as usize).wrapping_add(0_usize) as usize)),
    ));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_count_102: Value<usize> = Rc::new(RefCell::new(
        ((false as usize) as usize)
            .wrapping_add((((true as usize) as usize).wrapping_add(0_usize) as usize)),
    ));
);
pub fn __cpp2rust_index_among_105() -> usize {
    {
        return (1_usize).wrapping_add((({ __cpp2rust_index_among_106() }) as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_106() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_107() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_108() -> usize {
    {
        return (1_usize).wrapping_add((({ __cpp2rust_index_among_109() }) as usize));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_index_among_109() -> usize {
    {
        return 0_usize;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__int__T_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__T_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
impl Upcast<std___cpp2rust_alternatives_1__T_> for std___cpp2rust_alternatives_0__int__T_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__T_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__T_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__T_> for std___cpp2rust_alternatives_1__T_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__T_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__T_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__int__T_>(offset_of_field!(
                std___cpp2rust_alternatives_0__int__T_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__int__T_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__T_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__T_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__T_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__T_>(offset_of_field!(
                std___cpp2rust_alternatives_1__T_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_alternatives_0__int__T_>(offset_of_field!(
                std___cpp2rust_alternatives_0__int__T_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_0__int__T_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__T_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__int__T_ {
                __base: <std___cpp2rust_alternatives_1__T_>::default(),
                value: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__T_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<T>,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__T_ {
    fn upcast(__p: Ptr<std___cpp2rust_alternatives_1__T_>) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__T_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__T_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__T_>(offset_of_field!(
                std___cpp2rust_alternatives_1__T_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_1__T_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__T_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__T_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<T>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std___cpp2rust_alternatives_2_ {}
impl std___cpp2rust_alternatives_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_2_ {
    fn default() -> Self {
        { std___cpp2rust_alternatives_2_ {} }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__int__Bad_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__Bad_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
impl Upcast<std___cpp2rust_alternatives_1__Bad_> for std___cpp2rust_alternatives_0__int__Bad_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__Bad_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__Bad_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__Bad_> for std___cpp2rust_alternatives_1__Bad_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__Bad_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__Bad_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__int__Bad_>(offset_of_field!(
                std___cpp2rust_alternatives_0__int__Bad_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_0__int__Bad_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__Bad_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__Bad_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__Bad_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__Bad_>(offset_of_field!(
                std___cpp2rust_alternatives_1__Bad_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_alternatives_0__int__Bad_>(offset_of_field!(
                std___cpp2rust_alternatives_0__int__Bad_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_0__int__Bad_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__Bad_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__int__Bad_ {
                __base: <std___cpp2rust_alternatives_1__Bad_>::default(),
                value: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__Bad_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<Bad>,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__Bad_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_1__Bad_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__Bad_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__Bad_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__Bad_>(offset_of_field!(
                std___cpp2rust_alternatives_1__Bad_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_1__Bad_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__Bad_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__Bad_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<Bad>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__int__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__std_basic_string_char__,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
impl Upcast<std___cpp2rust_alternatives_1__std_basic_string_char__>
    for std___cpp2rust_alternatives_0__int__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_alternatives_1__std_basic_string_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__std_basic_string_char__>
    for std___cpp2rust_alternatives_1__std_basic_string_char__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__int__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_alternatives_0__int__std_basic_string_char__,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2_>
    for std___cpp2rust_alternatives_0__int__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__int__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__int__std_basic_string_char__>
    for std___cpp2rust_alternatives_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__int__std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_alternatives_1__std_basic_string_char__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_alternatives_0__int__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_alternatives_0__int__std_basic_string_char__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_alternatives_0__int__std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__int__std_basic_string_char__ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__int__std_basic_string_char__ {
                __base: <std___cpp2rust_alternatives_1__std_basic_string_char__>::default(),
                value: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<Vec<i8>>,
}
impl Upcast<std___cpp2rust_alternatives_2_>
    for std___cpp2rust_alternatives_1__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_1__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__std_basic_string_char__>
    for std___cpp2rust_alternatives_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_alternatives_1__std_basic_string_char__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_alternatives_1__std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__std_basic_string_char__ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__std_basic_string_char__ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<Vec<i8>>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__bool__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__std_basic_string_char__,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<bool>,
}
impl Upcast<std___cpp2rust_alternatives_1__std_basic_string_char__>
    for std___cpp2rust_alternatives_0__bool__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__bool__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_alternatives_1__std_basic_string_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__bool__std_basic_string_char__>
    for std___cpp2rust_alternatives_1__std_basic_string_char__
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_alternatives_0__bool__std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__bool__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_alternatives_0__bool__std_basic_string_char__,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2_>
    for std___cpp2rust_alternatives_0__bool__std_basic_string_char__
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__bool__std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__bool__std_basic_string_char__>
    for std___cpp2rust_alternatives_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__bool__std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_alternatives_1__std_basic_string_char__,
                    __base
                ),
            )
            .derived_ptr::<std___cpp2rust_alternatives_0__bool__std_basic_string_char__>(
                offset_of_field!(
                    std___cpp2rust_alternatives_0__bool__std_basic_string_char__,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_alternatives_0__bool__std_basic_string_char__ {}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__int_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<CxxVector<i32>>,
}
impl Upcast<std___cpp2rust_alternatives_1__int_>
    for std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_>
    for std___cpp2rust_alternatives_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__int_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_>(offset_of_field!(std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_, __base)))
    }
}
impl Upcast<std___cpp2rust_alternatives_2_>
    for std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_>
    for std___cpp2rust_alternatives_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_alternatives_1__int_>(offset_of_field!(std___cpp2rust_alternatives_1__int_, __base)).derived_ptr::<std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_>(offset_of_field!(std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_, __base)))
    }
}
impl std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_ {
                __base: <std___cpp2rust_alternatives_1__int_>::default(),
                value: Ptr::<CxxVector<i32>>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<i32>,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_1__int_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__int_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__int_>(offset_of_field!(
                std___cpp2rust_alternatives_1__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_1__int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__int_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__int_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std___cpp2rust_alternatives_0__std_monostate__std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_alternatives_1__std_mutex_,
    #[offset(8)]
    #[byte_size(8)]
    pub value: Ptr<std_monostate>,
}
impl Upcast<std___cpp2rust_alternatives_1__std_mutex_>
    for std___cpp2rust_alternatives_0__std_monostate__std_mutex_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__std_monostate__std_mutex_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__std_mutex_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__std_monostate__std_mutex_>
    for std___cpp2rust_alternatives_1__std_mutex_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_1__std_mutex_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__std_monostate__std_mutex_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_0__std_monostate__std_mutex_>(
                offset_of_field!(
                    std___cpp2rust_alternatives_0__std_monostate__std_mutex_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_alternatives_2_>
    for std___cpp2rust_alternatives_0__std_monostate__std_mutex_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_0__std_monostate__std_mutex_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_0__std_monostate__std_mutex_>
    for std___cpp2rust_alternatives_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_0__std_monostate__std_mutex_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__std_mutex_>(offset_of_field!(
                std___cpp2rust_alternatives_1__std_mutex_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_alternatives_0__std_monostate__std_mutex_>(
                offset_of_field!(
                    std___cpp2rust_alternatives_0__std_monostate__std_mutex_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_alternatives_0__std_monostate__std_mutex_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_0__std_monostate__std_mutex_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_0__std_monostate__std_mutex_ {
                __base: <std___cpp2rust_alternatives_1__std_mutex_>::default(),
                value: Ptr::<std_monostate>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std___cpp2rust_alternatives_1__std_mutex_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_alternatives_2_,
    #[offset(0)]
    #[byte_size(8)]
    pub value: Ptr<std_mutex>,
}
impl Upcast<std___cpp2rust_alternatives_2_> for std___cpp2rust_alternatives_1__std_mutex_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_alternatives_1__std_mutex_>,
    ) -> Ptr<std___cpp2rust_alternatives_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_alternatives_1__std_mutex_> for std___cpp2rust_alternatives_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_alternatives_2_>,
    ) -> Ptr<std___cpp2rust_alternatives_1__std_mutex_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_alternatives_1__std_mutex_>(offset_of_field!(
                std___cpp2rust_alternatives_1__std_mutex_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_alternatives_1__std_mutex_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_alternatives_1__std_mutex_ {
    fn default() -> Self {
        {
            std___cpp2rust_alternatives_1__std_mutex_ {
                __base: <std___cpp2rust_alternatives_2_>::default(),
                value: Ptr::<std_mutex>::null(),
            }
        }
    }
}
pub fn __cpp2rust_alternative_24(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__T_>,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_25(
    all: LvalueRef<std___cpp2rust_alternatives_1__T_>,
) -> LvalueRef<Ptr<T>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_40(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__Bad_>,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_49(
    all: LvalueRef<std___cpp2rust_alternatives_1__Bad_>,
) -> LvalueRef<Ptr<Bad>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_52(
    all: LvalueRef<std___cpp2rust_alternatives_0__int__std_basic_string_char__>,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_53(
    all: LvalueRef<std___cpp2rust_alternatives_1__std_basic_string_char__>,
) -> LvalueRef<Ptr<Vec<i8>>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_72(
    all: LvalueRef<std___cpp2rust_alternatives_0__std_vector_int__std_allocator_int____int_>,
) -> LvalueRef<Ptr<CxxVector<i32>>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_81(
    all: LvalueRef<std___cpp2rust_alternatives_1__int_>,
) -> LvalueRef<Ptr<i32>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_82(
    all: LvalueRef<std___cpp2rust_alternatives_0__std_monostate__std_mutex_>,
) -> LvalueRef<Ptr<std_monostate>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_95(
    all: LvalueRef<std___cpp2rust_alternatives_1__std_mutex_>,
) -> LvalueRef<Ptr<std_mutex>> {
    let all = all.as_pointer();
    return LvalueRef::bind(field_ptr!(all, value));
}
pub fn __cpp2rust_alternative_38(
    all: LvalueRef<Const<std___cpp2rust_alternatives_0__int__T_>>,
) -> Ptr<i32> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
pub fn __cpp2rust_alternative_39(
    all: LvalueRef<Const<std___cpp2rust_alternatives_1__T_>>,
) -> Ptr<T> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
pub fn __cpp2rust_alternative_50(
    all: LvalueRef<Const<std___cpp2rust_alternatives_0__int__Bad_>>,
) -> Ptr<i32> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
pub fn __cpp2rust_alternative_51(
    all: LvalueRef<Const<std___cpp2rust_alternatives_1__Bad_>>,
) -> Ptr<Bad> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
pub fn __cpp2rust_alternative_62(
    all: LvalueRef<Const<std___cpp2rust_alternatives_0__int__std_basic_string_char__>>,
) -> Ptr<i32> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
pub fn __cpp2rust_alternative_63(
    all: LvalueRef<Const<std___cpp2rust_alternatives_1__std_basic_string_char__>>,
) -> Ptr<Vec<i8>> {
    let all = all.const_cast();
    return all.with(|__s| __s.value.clone());
}
impl std_variant_int__T_ {}
impl std_variant_int__T_ {}
impl std_variant_int__Bad_ {}
impl std_variant_int__std_basic_string_char__ {}
impl std_variant_int__std_basic_string_char__ {}
impl std_variant_int__std_basic_string_char__ {}
impl std_variant_int__std_basic_string_char__ {}
impl std_variant_std_vector_int__std_allocator_int____int_ {}
impl std_variant_std_monostate__std_mutex_ {}
pub fn get_110(v: LvalueRef<std_variant_int__Bad_>) -> LvalueRef<i32> {
    let v = v.as_pointer();
    if (({ std_variant_int__Bad_::index(LvalueRef::bind((v).clone())) }) != (0_u64 as usize)) {
        ({ throwing___throw_bad_variant_access_111() });
    }
    return LvalueRef::bind(
        (({ __cpp2rust_alternative_40(LvalueRef::bind(field_ptr!(v, __all))) })
            .as_pointer()
            .read()),
    );
}
pub fn get_112(
    v: LvalueRef<std_variant_std_vector_int__std_allocator_int____int_>,
) -> LvalueRef<CxxVector<i32>> {
    let v = v.as_pointer();
    if (({
        std_variant_std_vector_int__std_allocator_int____int_::index(LvalueRef::bind((v).clone()))
    }) != (0_u64 as usize))
    {
        ({ throwing___throw_bad_variant_access_111() });
    }
    return LvalueRef::bind(
        (({ __cpp2rust_alternative_72(LvalueRef::bind(field_ptr!(v, __all))) })
            .as_pointer()
            .read()),
    );
}
pub fn get_113(v: LvalueRef<std_variant_int__T_>) -> LvalueRef<T> {
    let v = v.as_pointer();
    if (({ std_variant_int__T_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize)) {
        ({ throwing___throw_bad_variant_access_111() });
    }
    return LvalueRef::bind(
        (({
            __cpp2rust_alternative_25(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base)))
        })
        .as_pointer()
        .read()),
    );
}
pub fn get_114(v: LvalueRef<std_variant_int__Bad_>) -> LvalueRef<Bad> {
    let v = v.as_pointer();
    if (({ std_variant_int__Bad_::index(LvalueRef::bind((v).clone())) }) != (1_u64 as usize)) {
        ({ throwing___throw_bad_variant_access_111() });
    }
    return LvalueRef::bind(
        (({
            __cpp2rust_alternative_49(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base)))
        })
        .as_pointer()
        .read()),
    );
}
pub fn get_115(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> LvalueRef<Const<i32>> {
    let v = v.const_cast();
    if (({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((v).clone())) })
        != (0_u64 as usize))
    {
        ({ throwing___throw_bad_variant_access_111() });
    }
    return LvalueRef::bind(({ __cpp2rust_alternative_62(LvalueRef::bind(field_ptr!(v, __all))) }));
}
pub fn get_116(
    v: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let v = v.const_cast();
    if (({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((v).clone())) })
        != (1_u64 as usize))
    {
        ({ throwing___throw_bad_variant_access_111() });
    }
    return LvalueRef::bind(
        ({ __cpp2rust_alternative_63(LvalueRef::bind(field_ptr!(field_ptr!(v, __all), __base))) }),
    );
}
pub fn get_117(v: LvalueRef<std_variant_int__T_>) -> LvalueRef<T> {
    let v = v.as_pointer();
    return LvalueRef::bind(({ get_113(LvalueRef::bind((v).clone())) }).as_pointer());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_void__1_ {}
impl std___cpp2rust_visitor_void__1_ {
    pub fn visit_1_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__Bad_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        ({
            std___cpp2rust_visitor_void__1_::visit_from_2_0_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
        });
        return;
    }
    pub fn visit_from_2_0_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__Bad_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {
            if (({ std_variant_int__Bad_::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize))
            {
                ({
                    std___cpp2rust_visitor_void__1_::visit_from_2_1_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (v ).clone() ) , )
                });
                return;
            }
        }
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_semantics_cpp_73_16__int_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_110 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
        return;
    }
    pub fn visit_from_2_1_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref(
        f: RvalueRef<FnPtr<Generic>>,
        v: LvalueRef<std_variant_int__Bad_>,
    ) {
        let f = f.as_pointer();
        let v = v.as_pointer();
        {}
        ({
            std___cpp2rust_visitor_void__0_::visit_1_class__lambda_at_variant_semantics_cpp_73_16__struct_Bad_ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (( { get_114 ( LvalueRef ::bind ( (v ).clone() ) , ) } ) ).as_pointer() ) , )
        });
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_visitor_void__0_ {}
impl std___cpp2rust_visitor_void__0_ {
    pub fn visit_1_class__lambda_at_variant_semantics_cpp_73_16__int_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<i32>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_1(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
    pub fn visit_1_class__lambda_at_variant_semantics_cpp_73_16__struct_Bad_ref(
        f: RvalueRef<FnPtr<Generic>>,
        args: LvalueRef<Bad>,
    ) {
        let f = f.as_pointer();
        let args = args.as_pointer();
        {
            ({
                __invoke_2(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            });
        }
    }
}
pub fn visit_118(f: RvalueRef<FnPtr<Generic>>, variants: LvalueRef<std_variant_int__Bad_>) {
    let f = f.as_pointer();
    let variants = variants.as_pointer();
    if ({ std_variant_int__Bad_::valueless_by_exception(LvalueRef::bind((variants).clone())) })
        || (false)
    {
        ({ throwing___throw_bad_variant_access_111() });
    }
    ({
        std___cpp2rust_visitor_void__1_::visit_1_class__lambda_at_variant_semantics_cpp_73_16__class_std_variant_int__struct_Bad__ref ( RvalueRef ::bind ( (f ).clone() ) , LvalueRef ::bind ( (variants ).clone() ) , )
    });
    return;
}
pub fn __cpp2rust_variant_equal_119(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) })
            != (0_u64 as usize))
        {
            return ({
                __cpp2rust_variant_equal_120(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return ({
        (({ get_115(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } == {
        (({ get_115(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn __cpp2rust_variant_equal_120(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return (&(*({ get_116(LvalueRef::bind((a).clone())) })
        .const_cast()
        .upgrade()
        .deref()))
        == (&(*({ get_116(LvalueRef::bind((b).clone())) })
            .const_cast()
            .upgrade()
            .deref()));
}
pub fn __cpp2rust_variant_not_equal_121(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) })
            != (0_u64 as usize))
        {
            return ({
                __cpp2rust_variant_not_equal_122(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return ({
        (({ get_115(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } != {
        (({ get_115(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn __cpp2rust_variant_not_equal_122(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return (&(*({ get_116(LvalueRef::bind((a).clone())) })
        .const_cast()
        .upgrade()
        .deref()))
        != (&(*({ get_116(LvalueRef::bind((b).clone())) })
            .const_cast()
            .upgrade()
            .deref()));
}
pub fn __cpp2rust_variant_less_123(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) })
            != (0_u64 as usize))
        {
            return ({
                __cpp2rust_variant_less_124(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return ({
        (({ get_115(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } < {
        (({ get_115(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn __cpp2rust_variant_less_124(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return (*({ get_116(LvalueRef::bind((a).clone())) })
        .const_cast()
        .upgrade()
        .deref())
    .compare_chars(
        (*({ get_116(LvalueRef::bind((b).clone())) })
            .const_cast()
            .upgrade()
            .deref())
        .chars(),
    )
    .is_lt();
}
pub fn __cpp2rust_variant_greater_125(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) })
            != (0_u64 as usize))
        {
            return ({
                __cpp2rust_variant_greater_126(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return ({
        (({ get_115(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } > {
        (({ get_115(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn __cpp2rust_variant_greater_126(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return (*({ get_116(LvalueRef::bind((a).clone())) })
        .const_cast()
        .upgrade()
        .deref())
    .compare_chars(
        (*({ get_116(LvalueRef::bind((b).clone())) })
            .const_cast()
            .upgrade()
            .deref())
        .chars(),
    )
    .is_gt();
}
pub fn __cpp2rust_variant_less_equal_127(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) })
            != (0_u64 as usize))
        {
            return ({
                __cpp2rust_variant_less_equal_128(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return ({
        (({ get_115(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } <= {
        (({ get_115(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn __cpp2rust_variant_less_equal_128(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return (*({ get_116(LvalueRef::bind((a).clone())) })
        .const_cast()
        .upgrade()
        .deref())
    .compare_chars(
        (*({ get_116(LvalueRef::bind((b).clone())) })
            .const_cast()
            .upgrade()
            .deref())
        .chars(),
    )
    .is_le();
}
pub fn __cpp2rust_variant_greater_equal_129(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        if (({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) })
            != (0_u64 as usize))
        {
            return ({
                __cpp2rust_variant_greater_equal_130(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
        }
    }
    return ({
        (({ get_115(LvalueRef::bind((a).clone())) })
            .const_cast()
            .read())
    } >= {
        (({ get_115(LvalueRef::bind((b).clone())) })
            .const_cast()
            .read())
    });
}
pub fn __cpp2rust_variant_greater_equal_130(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {}
    return (*({ get_116(LvalueRef::bind((a).clone())) })
        .const_cast()
        .upgrade()
        .deref())
    .compare_chars(
        (*({ get_116(LvalueRef::bind((b).clone())) })
            .const_cast()
            .upgrade()
            .deref())
        .chars(),
    )
    .is_ge();
}
pub fn operator_eq_0(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) }) }
        != { ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((b).clone())) }) })
    {
        return false;
    }
    return ({
        std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
            (a).clone(),
        ))
    }) || ({
        __cpp2rust_variant_equal_119(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_ne_131(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) }) }
        != { ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((b).clone())) }) })
    {
        return true;
    }
    return (!({
        std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
            (a).clone(),
        ))
    })) && ({
        __cpp2rust_variant_not_equal_121(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_lt_132(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) }) }
        != { ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((b).clone())) }) })
    {
        return ({
            ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) })
                .wrapping_add(1_usize)
        } < {
            ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((b).clone())) })
                .wrapping_add(1_usize)
        });
    }
    return (!({
        std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
            (a).clone(),
        ))
    })) && ({
        __cpp2rust_variant_less_123(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_gt_133(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) }) }
        != { ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((b).clone())) }) })
    {
        return ({
            ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) })
                .wrapping_add(1_usize)
        } > {
            ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((b).clone())) })
                .wrapping_add(1_usize)
        });
    }
    return (!({
        std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
            (a).clone(),
        ))
    })) && ({
        __cpp2rust_variant_greater_125(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_le_134(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) }) }
        != { ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((b).clone())) }) })
    {
        return ({
            ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) })
                .wrapping_add(1_usize)
        } < {
            ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((b).clone())) })
                .wrapping_add(1_usize)
        });
    }
    return ({
        std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
            (a).clone(),
        ))
    }) || ({
        __cpp2rust_variant_less_equal_127(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
pub fn operator_ge_135(
    a: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    b: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) }) }
        != { ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((b).clone())) }) })
    {
        return ({
            ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((a).clone())) })
                .wrapping_add(1_usize)
        } > {
            ({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((b).clone())) })
                .wrapping_add(1_usize)
        });
    }
    return ({
        std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
            (a).clone(),
        ))
    }) || ({
        __cpp2rust_variant_greater_equal_129(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
pub fn swap_136(a: LvalueRef<std_variant_int__T_>, b: LvalueRef<std_variant_int__T_>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({ std_variant_int__T_::swap(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_variant_hash_true__int__std_basic_string_char__ {}
impl std___cpp2rust_variant_hash_true__int__std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        v: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) -> usize {
        let this = this.const_cast();
        let v = v.const_cast();
        return if ({
            std_variant_int__std_basic_string_char__::valueless_by_exception(LvalueRef::bind(
                (v).clone(),
            ))
        }) {
            (18446744073709551615 as usize)
        } else {
            ({
                std___cpp2rust_variant_hash_true__int__std_basic_string_char__::__hash_2_0(
                    LvalueRef::bind((v).clone()),
                )
            })
        };
    }
    fn __hash_2_0(v: LvalueRef<Const<std_variant_int__std_basic_string_char__>>) -> usize {
        let v = v.const_cast();
        {
            if (({ std_variant_int__std_basic_string_char__::index(LvalueRef::bind((v).clone())) })
                != (0_u64 as usize))
            {
                return ({
                    std___cpp2rust_variant_hash_true__int__std_basic_string_char__::__hash_2_1(
                        LvalueRef::bind((v).clone()),
                    )
                });
            }
        }
        return ({
            temporary!(__tmp_16: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (0_u64 as u64).wrapping_add(
                (({
                    std_hash_int_::operator_call(
                        LvalueRef::bind(temporary!(
                            __tmp_16 = Rc::new(RefCell::new(<std_hash_int_>::default()))
                        )),
                        (({ get_115(LvalueRef::bind((v).clone())) })
                            .const_cast()
                            .read()),
                    )
                }) as u64),
            )
        } as usize);
    }
    fn __hash_2_1(v: LvalueRef<Const<std_variant_int__std_basic_string_char__>>) -> usize {
        let v = v.const_cast();
        {}
        return ((1_u64 as u64).wrapping_add(
            (StringHash::hash(
                (&(*({ get_116(LvalueRef::bind((v).clone())) })
                    .const_cast()
                    .upgrade()
                    .deref())),
            ) as u64),
        ) as usize);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct T {
    #[offset(0)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut s: Ptr<i8>) {
        field!(this, n).write({
            let mut __bytes = (s).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
        {
            let __s = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
            (*log_137.with(Value::clone).borrow_mut()).append_chars(&__s);
        };
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, n).write(((*o.upgrade().deref()).n).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
        {
            let __s = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
            (*log_137.with(Value::clone).borrow_mut()).append_chars(&__s);
        };
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<T>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let o = o.as_pointer();
        field!(this, n).write(field!(o, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
            }
        });
        {
            let __s = (Ptr::<i8>::from_string_literal(b"M")).to_c_bytes();
            (*log_137.with(Value::clone).borrow_mut()).append_chars(&__s);
        };
    }
}
impl CopyAssignable for T {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<T>>) -> LvalueRef<T> {
        let this = this.as_pointer();
        let o = o.const_cast();
        {
            field!(this, n).write((o.with(|__s| __s.n.clone())));
        };
        {
            let __s = (Ptr::<i8>::from_string_literal(b"=")).to_c_bytes();
            (*log_137.with(Value::clone).borrow_mut()).append_chars(&__s);
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for T {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<T>) -> LvalueRef<T> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let o = o.as_pointer();
        {
            field!(this, n).write(field!(o, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        };
        {
            let __s = (Ptr::<i8>::from_string_literal(b"~")).to_c_bytes();
            (*log_137.with(Value::clone).borrow_mut()).append_chars(&__s);
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            let __s = (Ptr::<i8>::from_string_literal(b"d")).to_c_bytes();
            (*log_137.with(Value::clone).borrow_mut()).append_chars(&__s);
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
    }
}
libcc2rs::shared_static!(
    pub static log_137: Value<Vec<i8>> = {
        let __static: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                log_137.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(
    CppRecord,
    TriviallyDefaultConstructible,
    Destructible,
    TriviallyDestructible,
    Memberwise,
    MoveAssignable,
)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Bad {}
impl Bad {
    pub fn constructor_2(this: Ptr<Self>, mut _a0: i32) {
        ::libcc2rs::throw(Ptr::alloc(5), "int", [("i", |__p| Box::new(__p))]);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Bad>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(6), "int", [("i", |__p| Box::new(__p))]);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Bad>) {
        let _a0 = _a0.as_pointer();
    }
}
pub fn show_138(mut w: Ptr<i8>) {
    {
        {
            {
                {
                    let __bytes = (w).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes((&(*log_137.with(Value::clone).borrow()))))
                });
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        (*log_137.with(Value::clone).borrow_mut()).clear();
        (*log_137.with(Value::clone).borrow_mut()).push(0)
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(a, (std_variant_int__T_), |a| {
            temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_variant_int__T_::constructor_4_1(
                a.clone(),
                RvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(1)))),
            )
        });
        object!(b, (std_variant_int__T_), |b| {
            temporary!(__tmp_18: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_variant_int__T_::constructor_4_2(
                b.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_18,
                    T::constructor_1(__tmp_18.as_pointer(), Ptr::<i8>::from_string_literal(b"x"))
                )),
            )
        });
        ({ show_138(Ptr::<i8>::from_string_literal(b"init")) });
        assign!(a = b);
        ({ show_138(Ptr::<i8>::from_string_literal(b"copy")) });
        assign!(b = RvalueRef(a));
        ({ show_138(Ptr::<i8>::from_string_literal(b"move")) });
        {
            temporary!(__tmp_19: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_19,
                    T::constructor_1(__tmp_19.as_pointer(), Ptr::<i8>::from_string_literal(b"q"))
                );
                std_variant_int__T_::operator_assign_12_struct_T_0_1_0(
                    LvalueRef::bind(a.as_pointer()),
                    RvalueRef::bind(__tmp_19.as_pointer()),
                )
            })
        };
        ({ show_138(Ptr::<i8>::from_string_literal(b"conv")) });
        std_variant_int__T_::operator_assign_12_const_char__ref_arr2arr_0_1_0(
            LvalueRef::bind(a.as_pointer()),
            Ptr::<i8>::from_string_literal(b"z"),
        );
        ({ show_138(Ptr::<i8>::from_string_literal(b"lit")) });
        object!(c, (std_variant_int__T_), |c| {
            temporary!(__tmp_20: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_variant_int__T_::constructor_4_1(
                c.clone(),
                RvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(3)))),
            )
        });
        ({
            swap_136(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        });
        ({ show_138(Ptr::<i8>::from_string_literal(b"swap")) });
        {
            match ({
                let mut __tmp_22 =
                    { (({ std_variant_int__T_::index(LvalueRef::bind(a.as_pointer())) }) as u64) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_22)));
                libcc2rs::cout()
            },)
            {
                (__tmp_21,) => {
                    __tmp_21.with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(
                            (&(*({ get_117(LvalueRef::bind(c.as_pointer())) })
                                .as_pointer()
                                .upgrade()
                                .deref())
                            .n),
                        ))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
        ({
            swap_136(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        });
        ({ show_138(Ptr::<i8>::from_string_literal(b"swap2")) });
        ({
            std_variant_int__T_::emplace_13_1_const_char__ref_arr2arr_0(
                LvalueRef::bind(c.as_pointer()),
                Ptr::<i8>::from_string_literal(b"e"),
            )
        });
        ({ show_138(Ptr::<i8>::from_string_literal(b"emplace")) });
    }
    ({ show_138(Ptr::<i8>::from_string_literal(b"end")) });
    object!(v, std_variant_int__Bad_::constructor_1_1());
    match ::libcc2rs::catch::<()>(&["i"], || {
        {
            temporary!(__tmp_23: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_23 = Rc::new(RefCell::new(3)));
                std_variant_int__Bad_::emplace_13_1_int_0(
                    LvalueRef::bind(v.as_pointer()),
                    RvalueRef::bind(__tmp_23.as_pointer()),
                )
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut e: i32 = (__thrown.read());
                {
                    match (
                        match (
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((e)));
                                libcc2rs::cout()
                            },
                            {
                                ({
                                    std_variant_int__Bad_::valueless_by_exception(LvalueRef::bind(
                                        v.as_pointer(),
                                    ))
                                })
                            },
                        ) {
                            (__tmp_25, mut __tmp_26) => {
                                __tmp_25.with_mut(|__v: &mut Stream| __v.put((__tmp_26)));
                                (__tmp_25).clone()
                            }
                        },
                        {
                            (({ std_variant_int__Bad_::index(LvalueRef::bind(v.as_pointer())) })
                                == (18446744073709551615 as usize))
                        },
                    ) {
                        (__tmp_24, mut __tmp_27) => {
                            __tmp_24.with_mut(|__v: &mut Stream| __v.put((__tmp_27)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St18bad_variant_access"], || {
        {
            temporary!(__tmp_28: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_28 = Rc::new(RefCell::new(lambda!(
                        Generic,
                        {},
                        |_a0: LvalueRef<i32>| {
                            let _a0 = _a0.as_pointer();
                        },
                        |_a0: LvalueRef<Bad>| {
                            let _a0 = _a0.as_pointer();
                        }
                    )))
                );
                visit_118(
                    RvalueRef::bind(__tmp_28.as_pointer()),
                    LvalueRef::bind(v.as_pointer()),
                )
            })
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) =
                __caught.get::<Ptr<std_bad_variant_access>>("St18bad_variant_access")
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"bad\n")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(
        w,
        std_variant_int__Bad_::constructor_2(LvalueRef::bind(v.as_pointer()))
    );
    {
        {
            let mut __tmp_29 = {
                ({ std_variant_int__Bad_::valueless_by_exception(LvalueRef::bind(w.as_pointer())) })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_29)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        temporary!(__tmp_30: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_30 = Rc::new(RefCell::new(4)));
            std_variant_int__Bad_::operator_assign_12_int_0_0_0(
                LvalueRef::bind(v.as_pointer()),
                RvalueRef::bind(__tmp_30.as_pointer()),
            )
        })
    };
    {
        {
            let mut __tmp_31 = {
                (({ get_110(LvalueRef::bind(v.as_pointer())) })
                    .as_pointer()
                    .read())
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_31)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    const _: () = assert!(
        true,
        "!std::is_copy_constructible_v<std::variant<int, std::unique_ptr<int>>>"
    );;
    const _: () = assert!(
        true,
        "std::is_move_constructible_v<std::variant<int, std::unique_ptr<int>>>"
    );;
    const _: () = assert!(
        true,
        "!std::is_copy_assignable_v<std::variant<std::unique_ptr<int>>>"
    );;
    const _: () = assert!(
        true,
        "!std::is_move_constructible_v<std::variant<std::mutex>>"
    );;
    const _: () = assert!(
        true,
        "std::is_nothrow_move_constructible_v<std::variant<int, std::string>>"
    );;
    const _: () = assert!(true, "!std::is_default_constructible_v<std::variant<T>>");;
    const _: () = assert!(
        true,
        "!std::is_constructible_v<std::variant<int>, std::string>"
    );;
    const _: () = assert!(
        true,
        "!std::is_default_constructible_v<std::hash<std::variant<T>>>"
    );;
    const _: () = assert!(
        true,
        "std::is_same_v<decltype(std::variant<bool, std::string>(\"s\").index()),\n                     size_t>"
    );;
    object!(p, (std_variant_int__std_basic_string_char__), |p| {
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_variant_int__std_basic_string_char__::constructor_4_2(
            p.clone(),
            RvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(5)))),
        )
    });
    object!(
        q,
        std_variant_int__std_basic_string_char__::constructor_4_3(Ptr::<i8>::from_string_literal(
            b"abc"
        ))
    );
    {
        match (
            match (
                match (
                    match (
                        match (
                            match (
                                {
                                    let mut __tmp_39 = {
                                        ({
                                            operator_lt_132(
                                                LvalueRef::bind(p.as_pointer()),
                                                LvalueRef::bind(q.as_pointer()),
                                            )
                                        })
                                    };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_39)));
                                    libcc2rs::cout()
                                },
                                {
                                    ({
                                        operator_eq_0(
                                            LvalueRef::bind(p.as_pointer()),
                                            LvalueRef::bind(q.as_pointer()),
                                        )
                                    })
                                },
                            ) {
                                (__tmp_38, mut __tmp_40) => {
                                    __tmp_38.with_mut(|__v: &mut Stream| __v.put((__tmp_40)));
                                    (__tmp_38).clone()
                                }
                            },
                            {
                                ({
                                    operator_ne_131(
                                        LvalueRef::bind(p.as_pointer()),
                                        LvalueRef::bind(q.as_pointer()),
                                    )
                                })
                            },
                        ) {
                            (__tmp_37, mut __tmp_41) => {
                                __tmp_37.with_mut(|__v: &mut Stream| __v.put((__tmp_41)));
                                (__tmp_37).clone()
                            }
                        },
                        {
                            ({
                                operator_gt_133(
                                    LvalueRef::bind(q.as_pointer()),
                                    LvalueRef::bind(p.as_pointer()),
                                )
                            })
                        },
                    ) {
                        (__tmp_36, mut __tmp_42) => {
                            __tmp_36.with_mut(|__v: &mut Stream| __v.put((__tmp_42)));
                            (__tmp_36).clone()
                        }
                    },
                    {
                        ({
                            operator_le_134(
                                LvalueRef::bind(q.as_pointer()),
                                LvalueRef::bind(q.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_35, mut __tmp_43) => {
                        __tmp_35.with_mut(|__v: &mut Stream| __v.put((__tmp_43)));
                        (__tmp_35).clone()
                    }
                },
                {
                    ({
                        operator_ge_135(
                            LvalueRef::bind(p.as_pointer()),
                            LvalueRef::bind(q.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_34, mut __tmp_44) => {
                    __tmp_34.with_mut(|__v: &mut Stream| __v.put((__tmp_44)));
                    (__tmp_34).clone()
                }
            },
            {
                (({
                    std_variant_int__std_basic_string_char__::index(LvalueRef::bind(q.as_pointer()))
                }) as u64)
            },
        ) {
            (__tmp_33, mut __tmp_45) => {
                __tmp_33.with_mut(|__v: &mut Stream| __v.put((__tmp_45)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        temporary!(__tmp_46: Value<std_variant_int__std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_46,
                std_variant_int__std_basic_string_char__::constructor_1_1(__tmp_46.as_pointer())
            );
            assign!(q = RvalueRef(__tmp_46))
        })
    };
    {
        {
            let mut __tmp_47 = {
                (({
                    std_variant_int__std_basic_string_char__::index(LvalueRef::bind(q.as_pointer()))
                }) as u64)
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_47)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(
        l,
        (std_variant_std_vector_int__std_allocator_int____int_),
        |l| {
            temporary!(__tmp_49: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_48: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_variant_std_vector_int__std_allocator_int____int_::constructor_8_1(
                l.clone(),
                Tag::new(),
                ParameterObject::bind(temporary!(
                    __tmp_48 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_49 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))
                        )
                        .decay()),
                        3
                    )))
                )),
            )
        }
    );
    {
        temporary!(__tmp_51: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_50: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_50 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_51 = Rc::new(RefCell::new(Box::<[_]>::from([4, 5,]))))
                        .decay()),
                    2
                )))
            );
            temporary!(__tmp_52 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            std_variant_std_vector_int__std_allocator_int____int_::emplace_16_class_std_vector_int__int_class_std_allocator_int__0 ( LvalueRef::bind(l .as_pointer() ) , ParameterObject::bind(__tmp_50.as_pointer()) , RvalueRef ::bind ( __tmp_52.as_pointer() ) , )
        })
    };
    {
        {
            let mut __tmp_53 = {
                (((*({ get_112(LvalueRef::bind(l.as_pointer())) })
                    .as_pointer()
                    .upgrade()
                    .deref())
                .size()) as u64)
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_53)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(hs, (std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____ ), |hs| { temporary!(__tmp_56: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_57: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_55: Value<Box<[ std_variant_int__std_basic_string_char__ ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_54: Value<CxxInitializerList<std_variant_int__std_basic_string_char__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_58: Value<std_hash_std_variant_int__std_basic_string_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_59: Value<std_equal_to_std_variant_int__std_basic_string_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_60: Value<CxxAllocator<std_variant_int__std_basic_string_char__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_set_std_variant_int__std_basic_string_char____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char____::constructor_13(hs.clone(), ParameterObject::bind(temporary!(__tmp_54 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_55, { let mut _elements = ::libcc2rs::ElementsGuard::new({ let __first = __tmp_55.as_pointer().decay().offset(0); move |__i| { Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i))); } }); std_variant_int__std_basic_string_char__::constructor_4_2(__tmp_55.as_pointer().decay().offset(0), RvalueRef::bind(temporary!(__tmp_56 = Rc::new(RefCell::new(1 ))) )) ;
_elements.constructed(); std_variant_int__std_basic_string_char__::constructor_4_4(__tmp_55.as_pointer().decay().offset(1), Ptr::<i8 >::from_string_literal(b"a" ) ) ;
_elements.constructed(); std_variant_int__std_basic_string_char__::constructor_4_2(__tmp_55.as_pointer().decay().offset(2), RvalueRef::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(1 ))) )) ;
_elements.constructed(); std_variant_int__std_basic_string_char__::constructor_4_4(__tmp_55.as_pointer().decay().offset(3), Ptr::<i8 >::from_string_literal(b"b" ) ) ;
_elements.constructed(); std_variant_int__std_basic_string_char__::constructor_4_4(__tmp_55.as_pointer().decay().offset(4), Ptr::<i8 >::from_string_literal(b"a" ) ) ;
_elements.constructed(); } ).decay() ), 5) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_58 = Rc::new(RefCell::new(<std_hash_std_variant_int__std_basic_string_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_59 = Rc::new(RefCell::new(<std_equal_to_std_variant_int__std_basic_string_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_60 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        {
            let mut __tmp_61 = {
                (({
                    std___cpp2rust_hash_table_std_variant_int__std_basic_string_char____std_variant_int__std_basic_string_char____std___cpp2rust_key_of_set_std_variant_int__std_basic_string_char_____std_hash_std_variant_int__std_basic_string_char_____std_equal_to_std_variant_int__std_basic_string_char_____std_allocator_std_variant_int__std_basic_string_char_____true_::size ( LvalueRef::bind(field_ptr!(hs .as_pointer() , __base) ) , )
                }) as u64)
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_61)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(m, std_variant_std_monostate__std_mutex_::constructor_1_1());
    ({
        std_variant_std_monostate__std_mutex_::emplace_15_class_std_mutex_0(LvalueRef::bind(
            m.as_pointer(),
        ))
    });
    {
        match ({
            let mut __tmp_63 = {
                (({ std_variant_std_monostate__std_mutex_::index(LvalueRef::bind(m.as_pointer())) })
                    as u64)
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_63)));
            libcc2rs::cout()
        },)
        {
            (__tmp_62,) => {
                __tmp_62.with_mut(|__v: &mut Stream| {
                    __v.put(
                        ({
                            operator_le_23(<std_monostate>::default(), <std_monostate>::default())
                        }),
                    )
                });
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn throwing___throw_bad_variant_access_111() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<std_bad_variant_access as ZeroInitialization>::zero_init());
            std_bad_variant_access::constructor_1(__p.clone());
            __p
        },
        "std::bad_variant_access",
        [
            ("St18bad_variant_access", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
            }),
        ],
    );
}
impl Swappable for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    type IndirectionResult = LvalueRef<Const<std_variant_int__std_basic_string_char__>>;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_variant_int__std_basic_string_char__>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_std_variant_int__std_basic_string_char___ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_std_variant_int__std_basic_string_char___ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for T {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        T::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_variant_int__std_basic_string_char____true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_variant_bool__std_basic_string_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_bool__std_basic_string_char__::copy_assign is never defined")
    }
}
impl Destructible for std_variant_bool__std_basic_string_char__ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_variant_bool__std_basic_string_char__::destroy is never defined")
    }
}
impl MoveAssignable for std_variant_bool__std_basic_string_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_bool__std_basic_string_char__::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_int__Bad_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__Bad_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_variant_int__Bad_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_variant_int__Bad_::move_assign is never defined")
    }
}
impl CopyAssignable for std_variant_std_vector_int__std_allocator_int____int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_std_vector_int__std_allocator_int____int_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_variant_std_vector_int__std_allocator_int____int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_variant_std_vector_int__std_allocator_int____int_::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = variant_npos_22.with(|_| ());
    let _ = __copies_26.with(|_| ());
    let _ = __moves_29.with(|_| ());
    let _ = __copy_assigns_32.with(|_| ());
    let _ = __move_assigns_35.with(|_| ());
    let _ = __copies_41.with(|_| ());
    let _ = __moves_43.with(|_| ());
    let _ = __copy_assigns_45.with(|_| ());
    let _ = __move_assigns_47.with(|_| ());
    let _ = __copies_54.with(|_| ());
    let _ = __moves_56.with(|_| ());
    let _ = __copy_assigns_58.with(|_| ());
    let _ = __move_assigns_60.with(|_| ());
    let _ = __copies_64.with(|_| ());
    let _ = __moves_66.with(|_| ());
    let _ = __copy_assigns_68.with(|_| ());
    let _ = __move_assigns_70.with(|_| ());
    let _ = __copies_73.with(|_| ());
    let _ = __moves_75.with(|_| ());
    let _ = __copy_assigns_77.with(|_| ());
    let _ = __move_assigns_79.with(|_| ());
    let _ = __copies_83.with(|_| ());
    let _ = __moves_86.with(|_| ());
    let _ = __copy_assigns_89.with(|_| ());
    let _ = __move_assigns_92.with(|_| ());
    let _ = variant_size_v_96.with(|_| ());
    let _ = variant_size_v_98.with(|_| ());
    let _ = __cpp2rust_count_99.with(|_| ());
    let _ = __cpp2rust_count_102.with(|_| ());
    let _ = log_137.with(|_| ());
}
