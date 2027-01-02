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
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<std_stacktrace_entry>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____ { }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____ { type DifferenceType = i64 ; type ValueType = std_stacktrace_entry ; type Pointer = Ptr< std_stacktrace_entry > ; type Reference = LvalueRef<Const<std_stacktrace_entry >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_using_allocator_std_stacktrace_entry_ {}
impl std___cpp2rust_using_allocator_std_stacktrace_entry_ {
    pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__const_class_std_stacktrace_entry_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_stacktrace_entry_>>,
        args: LvalueRef<Const<std_stacktrace_entry>>,
    ) -> std_stacktrace_entry {
        let allocator = allocator.const_cast();
        let args = args.const_cast();
        {
            return *args.upgrade().deref();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__class_std_stacktrace_entry_ref(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_stacktrace_entry_>>,
        args: LvalueRef<std_stacktrace_entry>,
    ) -> std_stacktrace_entry {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return *args.upgrade().deref();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__class_std_stacktrace_entry(
        allocator: LvalueRef<Const<std_pmr_polymorphic_allocator_std_stacktrace_entry_>>,
        args: RvalueRef<std_stacktrace_entry>,
    ) -> std_stacktrace_entry {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return *args.upgrade().deref();
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ {}
impl std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        trace: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let trace = trace.const_cast();
        let mut value: usize = {
            std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                (trace).clone(),
            ))
        };
        {
            let mut i: usize = 0_usize;
            'loop_: while { i } < {
                {
                    std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(
                        LvalueRef::bind((trace).clone()),
                    )
                }
            } {
                'for_body: {
                    value =   (   ( value ) . wrapping_mul ( 31_usize ) as u64   ) . wrapping_add (   ( { std_stacktrace_entry::native_handle ( LvalueRef::bind((  { std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind((trace ).clone()) , i , ) }   ).const_cast() ) , ) } ) as u64   ) as usize   ;
                }
                i.prefix_inc();
            }
        }
        return value;
    }
}
pub type std_memory_order = i32;
pub const std_memory_order_relaxed: std_memory_order = 0;
pub const std_memory_order_consume: std_memory_order = 1;
pub const std_memory_order_acquire: std_memory_order = 2;
pub const std_memory_order_release: std_memory_order = 3;
pub const std_memory_order_acq_rel: std_memory_order = 4;
pub const std_memory_order_seq_cst: std_memory_order = 5;
thread_local!(
    pub static memory_order_seq_cst_0: Value<std_memory_order> =
        Rc::new(RefCell::new(std_memory_order_seq_cst));
);
pub fn __cpp2rust_clear_padding_1(_a0: LvalueRef<Ptr<std_pmr_memory_resource>>) {
    let _a0 = _a0.as_pointer();
}
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub  fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<Ptr< std_pmr_memory_resource > >, ) { let value = value.as_pointer(); std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind((value ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_,
}
impl std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn load ( this: LvalueRef<Const<Self>> , mut _a0 : std_memory_order , ) -> Ptr< std_pmr_memory_resource > { let this = this.const_cast(); return ::libcc2rs::atomic_load(  { std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ) ;
} pub fn exchange ( this: LvalueRef<Const<Self>> , mut value : Ptr< std_pmr_memory_resource > , mut _a1 : std_memory_order , ) -> Ptr< std_pmr_memory_resource > { let this = this.const_cast(); return ::libcc2rs::atomic_exchange(  { std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_::__object ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   , value ) ;
} }
impl Default for std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { fn default() -> Self { { std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { __base : <std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ >::default() , } } } }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub  fn constructor_2_1(this: Ptr<Self>, value: LvalueRef<Ptr< std_pmr_memory_resource > >, ) { let value = value.as_pointer(); std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind((value ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { fn default() -> Self { { std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ { __base : <std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<std_pmr_memory_resource>,
}
impl std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    fn constructor_2(this: Ptr<Self>, value: LvalueRef<Ptr<std_pmr_memory_resource>>) {
        let value = value.as_pointer();
        field!(this, value_).write(value.read());
        {
            {
                __cpp2rust_clear_padding_1(LvalueRef::bind(field_ptr!(this, value_)))
            };
        }
    }
    fn __object(this: LvalueRef<Const<Self>>) -> Ptr<Ptr<std_pmr_memory_resource>> {
        let this = this.const_cast();
        return field_ptr!(this, value_);
    }
}
impl Default for std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
    fn default() -> Self {
        {
            std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr_ {
                value_: Ptr::<std_pmr_memory_resource>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_atomic_std_pmr_memory_resource_ptr_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ , }
impl std_atomic_std_pmr_memory_resource_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, value: Ptr<std_pmr_memory_resource>) {
        let value: Value<Ptr<std_pmr_memory_resource>> = Rc::new(RefCell::new(value));
        std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::constructor_2_1(field_ptr!(this, __base), LvalueRef::bind(value .as_pointer() )) ;
    }
}
impl Default for std_atomic_std_pmr_memory_resource_ptr_ {
    fn default() -> Self {
        {
            std_atomic_std_pmr_memory_resource_ptr_ { __base : <std___cpp2rust_atomic_pointer_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__ >::default() , }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_pmr_memory_resource {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_pmr_memory_resource_VTable>,
}
pub struct std_pmr_memory_resource_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std_pmr_memory_resource>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_pmr_memory_resource>),
    pub __destroy: fn(Ptr<std_pmr_memory_resource>),
    pub do_allocate: fn(LvalueRef<std_pmr_memory_resource>, usize, usize) -> AnyPtr,
    pub do_deallocate: fn(LvalueRef<std_pmr_memory_resource>, AnyPtr, usize, usize),
    pub do_is_equal: fn(
        LvalueRef<Const<std_pmr_memory_resource>>,
        LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool,
}
impl std_pmr_memory_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr_memory_resource>(c"NSt3pmr15memory_resourceE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        do_allocate: |__this, __a0, __a1| pure_virtual_call(),
        do_deallocate: |__this, __a0, __a1, __a2| pure_virtual_call(),
        do_is_equal: |__this, __a0| pure_virtual_call(),
    };
    pub fn do_allocate_virtual(
        this: LvalueRef<std_pmr_memory_resource>,
        __a0: usize,
        __a1: usize,
    ) -> AnyPtr {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().do_allocate;
        __f(this, __a0, __a1)
    }
    pub fn do_deallocate_virtual(
        this: LvalueRef<std_pmr_memory_resource>,
        __a0: AnyPtr,
        __a1: usize,
        __a2: usize,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().do_deallocate;
        __f(this, __a0, __a1, __a2)
    }
    pub fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr_memory_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_is_equal;
        __f(this, __a0)
    }
}
impl std_pmr_memory_resource {
    fn delete_virtual(__p: Ptr<std_pmr_memory_resource>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_pmr_memory_resource {
    fn destroy_virtual(this: LvalueRef<std_pmr_memory_resource>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_pmr_memory_resource {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_pmr_memory_resource>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    pub fn allocate(this: LvalueRef<Self>, mut bytes: usize, mut alignment: usize) -> AnyPtr {
        let this = this.as_pointer();
        return {
            std_pmr_memory_resource::do_allocate_virtual(
                LvalueRef::bind(this.clone()),
                bytes,
                alignment,
            )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: AnyPtr,
        mut bytes: usize,
        mut alignment: usize,
    ) {
        let this = this.as_pointer();
        {
            std_pmr_memory_resource::do_deallocate_virtual(
                LvalueRef::bind(this.clone()),
                (memory).clone(),
                bytes,
                alignment,
            )
        };
    }
    pub fn is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_pmr_memory_resource::do_is_equal_virtual(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
}
impl Destructible for std_pmr_memory_resource {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_pmr_memory_resource::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn operator_eq_4(
    a: LvalueRef<Const<std_pmr_memory_resource>>,
    b: LvalueRef<Const<std_pmr_memory_resource>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (a).clone() } == { (b).clone() })
        || ({
            std_pmr_memory_resource::is_equal(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_pmr___cpp2rust_new_delete_resource {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_pmr_memory_resource,
}
impl std_pmr___cpp2rust_new_delete_resource {
    const __VTABLE_0: std_pmr_memory_resource_VTable = std_pmr_memory_resource_VTable {
        __type: TypeInfo::of::<std_pmr___cpp2rust_new_delete_resource>(
            c"NSt3pmr30__cpp2rust_new_delete_resourceE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_pmr___cpp2rust_new_delete_resource>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        do_allocate: |__this, __a0, __a1| {
            std_pmr___cpp2rust_new_delete_resource::do_allocate(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                        offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
                    ),
                ),
                __a0,
                __a1,
            )
        },
        do_deallocate: |__this, __a0, __a1, __a2| {
            std_pmr___cpp2rust_new_delete_resource::do_deallocate(
                LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                        offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
                    ),
                ),
                __a0,
                __a1,
                __a2,
            )
        },
        do_is_equal: |__this, __a0| {
            std_pmr___cpp2rust_new_delete_resource::do_is_equal(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std_pmr___cpp2rust_new_delete_resource>(
                        offset_of_field!(std_pmr___cpp2rust_new_delete_resource, __base),
                    ),
                ),
                __a0,
            )
        },
    };
    pub fn do_allocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>,
        __a0: usize,
        __a1: usize,
    ) -> AnyPtr {
        std_pmr_memory_resource::do_allocate_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn do_deallocate_virtual(
        this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>,
        __a0: AnyPtr,
        __a1: usize,
        __a2: usize,
    ) {
        std_pmr_memory_resource::do_deallocate_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
            __a2,
        )
    }
    pub fn do_is_equal_virtual(
        this: LvalueRef<Const<std_pmr___cpp2rust_new_delete_resource>>,
        __a0: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        std_pmr_memory_resource::do_is_equal_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    fn delete_virtual(__p: Ptr<std_pmr___cpp2rust_new_delete_resource>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    fn destroy_virtual(this: LvalueRef<std_pmr___cpp2rust_new_delete_resource>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_pmr___cpp2rust_new_delete_resource {
    fn do_allocate(this: LvalueRef<Self>, mut bytes: usize, mut alignment: usize) -> AnyPtr {
        let this = this.as_pointer();
        if alignment > (16_u64 as usize) {
            return libcc2rs::c_aligned_alloc((alignment) as usize, bytes);
        }
        return { throwing_operator_New_5(bytes) };
    }
    fn do_deallocate(
        this: LvalueRef<Self>,
        mut memory: AnyPtr,
        mut _a1: usize,
        mut alignment: usize,
    ) {
        let this = this.as_pointer();
        if alignment > (16_u64 as usize) {
            libcc2rs::c_free((memory).clone());
        } else {
            libcc2rs::c_free((memory).clone());
        }
    }
    fn do_is_equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_pmr_memory_resource>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (field_ptr!(this, __base)) == (other);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_pmr___cpp2rust_new_delete_resource>>,
    ) {
        let _a0 = _a0.const_cast();
        std_pmr_memory_resource::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_pmr___cpp2rust_new_delete_resource>) {
        let _a0 = _a0.as_pointer();
        std_pmr_memory_resource::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_pmr_memory_resource::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_pmr___cpp2rust_new_delete_resource::__VTABLE_0,
        ));
    }
}
pub fn new_delete_resource_6() -> Ptr<std_pmr_memory_resource> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    resource_7_guard.init(|| {
        let __static: Value<Ptr<std_pmr_memory_resource>> = Rc::new(RefCell::new(
            ({
                let __p = Ptr::alloc(
                    <std_pmr___cpp2rust_new_delete_resource as ZeroInitialization>::zero_init(),
                );
                std_pmr___cpp2rust_new_delete_resource::constructor_1(__p.clone());
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        ));
        libcc2rs::put_static_value(__static);
        let _ = resource_7.with(|_| ());
    });
    return (*resource_7.with(Value::clone).borrow()).clone();
}
pub fn __cpp2rust_default_resource_8() -> LvalueRef<std_atomic_std_pmr_memory_resource_ptr_> {
    let _ = resource_9.with(|_| ());
    return LvalueRef::bind(resource_9.with(|v| v.as_pointer()));
}
pub fn get_default_resource_10() -> Ptr<std_pmr_memory_resource> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return {
        std___cpp2rust_atomic_scalar_std_pmr_memory_resource_ptr__std___cpp2rust_atomic_object_std_pmr_memory_resource_ptr__::load ( LvalueRef::bind(field_ptr!(field_ptr!((  { __cpp2rust_default_resource_8 ( ) }   ).as_pointer() , __base) , __base) ) , memory_order_seq_cst_0 .with(|rc| *rc.borrow()) , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
    #[offset(0)]
    #[byte_size(8)]
    resource_: Ptr<std_pmr_memory_resource>,
}
impl std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<std_stacktrace_entry> {
        let this = this.as_pointer();
        if count
            > ((((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
                .wrapping_div(8usize as u64) as usize)
        {
            ::libcc2rs::throw(
                {
                    let __p =
                        Ptr::alloc(<std_bad_array_new_length as ZeroInitialization>::zero_init());
                    std_bad_array_new_length::constructor_1(__p.clone());
                    __p
                },
                "bad_array_new_length",
                [
                    ("St20bad_array_new_length", |__p| Box::new(__p)),
                    ("St9bad_alloc", |__p| {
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
        return ({
            std_pmr_memory_resource::allocate(
                LvalueRef::bind(field!(this, resource_).cloned()),
                (count as u64).wrapping_mul(8usize as u64) as usize,
                8usize,
            )
        })
        .reinterpret_cast::<std_stacktrace_entry>();
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: Ptr<std_stacktrace_entry>,
        mut count: usize,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            std_pmr_memory_resource::deallocate(
                LvalueRef::bind(field!(this, resource_).cloned()),
                (memory).to_any(),
                (count as u64).wrapping_mul(8usize as u64) as usize,
                8usize,
            )
        };
    }
    pub fn select_on_container_copy_construction(
        this: LvalueRef<Const<Self>>,
    ) -> std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
        let this = this.const_cast();
        return <std_pmr_polymorphic_allocator_std_stacktrace_entry_>::default();
    }
    pub fn resource(this: LvalueRef<Const<Self>>) -> Ptr<std_pmr_memory_resource> {
        let this = this.const_cast();
        return field!(this, resource_).cloned();
    }
    pub fn construct_14_class_std_stacktrace_entry_const_class_std_stacktrace_entry_ref(
        this: LvalueRef<Self>,
        mut object: Ptr<std_stacktrace_entry>,
        args: LvalueRef<Const<std_stacktrace_entry>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            let __p = ((object).to_any()).reinterpret_cast::<std_stacktrace_entry>();
            (__p.clone()).write(  { std___cpp2rust_using_allocator_std_stacktrace_entry_::make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__const_class_std_stacktrace_entry_ref ( LvalueRef ::bind ( (this ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ) ;
            __p
        };
    }
    pub fn construct_14_class_std_stacktrace_entry_class_std_stacktrace_entry_ref(
        this: LvalueRef<Self>,
        mut object: Ptr<std_stacktrace_entry>,
        args: LvalueRef<std_stacktrace_entry>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            let __p = ((object).to_any()).reinterpret_cast::<std_stacktrace_entry>();
            (__p.clone()).write(  { std___cpp2rust_using_allocator_std_stacktrace_entry_::make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__class_std_stacktrace_entry_ref ( LvalueRef ::bind ( (this ).clone() ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ) ;
            __p
        };
    }
    pub fn construct_14_class_std_stacktrace_entry_class_std_stacktrace_entry(
        this: LvalueRef<Self>,
        mut object: Ptr<std_stacktrace_entry>,
        args: RvalueRef<std_stacktrace_entry>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            let __p = ((object).to_any()).reinterpret_cast::<std_stacktrace_entry>();
            (__p.clone()).write(  { std___cpp2rust_using_allocator_std_stacktrace_entry_::make_1_class_std_pmr_polymorphic_allocator_class_std_stacktrace_entry__class_std_stacktrace_entry ( LvalueRef ::bind ( (this ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ) ;
            __p
        };
    }
    pub fn destroy_15_class_std_stacktrace_entry(
        this: LvalueRef<Self>,
        mut object: Ptr<std_stacktrace_entry>,
    ) {
        let this = this.as_pointer();
    }
}
impl Default for std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
    fn default() -> Self {
        {
            std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
                resource_: ({ get_default_resource_10() }),
            }
        }
    }
}
pub fn operator_eq_11(
    a: LvalueRef<Const<std_pmr_polymorphic_allocator_std_stacktrace_entry_>>,
    b: LvalueRef<Const<std_pmr_polymorphic_allocator_std_stacktrace_entry_>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_eq_4(
            LvalueRef::bind({
                std_pmr_polymorphic_allocator_std_stacktrace_entry_::resource(LvalueRef::bind(
                    (a).clone(),
                ))
            }),
            LvalueRef::bind({
                std_pmr_polymorphic_allocator_std_stacktrace_entry_::resource(LvalueRef::bind(
                    (b).clone(),
                ))
            }),
        )
    };
}
thread_local!(
    static resource_7: Value<Ptr<std_pmr_memory_resource>> = libcc2rs::take_static_value();
);
static resource_7_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
thread_local!(
    static resource_9: Value<std_atomic_std_pmr_memory_resource_ptr_> = {
        let __v: Value<std_atomic_std_pmr_memory_resource_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_atomic_std_pmr_memory_resource_ptr_::constructor_2(__v.as_pointer(), {
            new_delete_resource_6()
        });
        __v
    };
);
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
pub fn operator_eq_13(
    a: LvalueRef<Const<std_stacktrace_entry>>,
    b: LvalueRef<Const<std_stacktrace_entry>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, handle_).read() } == { field!(b, handle_).read() };
}
pub fn operator_cmp_14(
    a: LvalueRef<Const<std_stacktrace_entry>>,
    b: LvalueRef<Const<std_stacktrace_entry>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(field!(a, handle_).read()),
        &(field!(b, handle_).read()),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_stacktrace_entry {
    #[offset(0)]
    handle_: usize,
}
impl std_stacktrace_entry {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn native_handle(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, handle_).read();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, handle_).read() != 0_usize;
    }
    pub fn description(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(vec![0]);
        return;
    }
    pub fn source_file(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(vec![0]);
        return;
    }
    pub fn source_line(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return 0_u32;
    }
}
impl Default for std_stacktrace_entry {
    fn default() -> Self {
        { std_stacktrace_entry { handle_: 0_usize } }
    }
}
pub fn operator_eq_15(
    a: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
    b: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = a.const_cast();
    let b = b.const_cast();
    if {
        {
            std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                (a).clone(),
            ))
        }
    } != {
        {
            std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                (b).clone(),
            ))
        }
    } {
        return false;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < {
            {
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                    (a).clone(),
                ))
            }
        } {
            'for_body: {
                if !({
                    operator_eq_13 ( LvalueRef ::bind ( (  { std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind((a ).clone()) , i , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind((b ).clone()) , i , ) }   ).const_cast() ) , )
                }) {
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    return true;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_basic_stacktrace_std_allocator_std_stacktrace_entry__ {
    #[offset(0)]
    #[byte_size(24)]
    entries_: CxxVector<std_stacktrace_entry>,
}
impl std_basic_stacktrace_std_allocator_std_stacktrace_entry__ {
    pub fn current_1(
        __return: Ptr<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>,
        allocator: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_2(
            __return.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        return;
    }
    pub fn current_3(
        __return: Ptr<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>,
        mut _a0: usize,
        mut _a1: usize,
        allocator: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_2(
            __return.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, entries_), ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entries_)));
            }
        });
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        allocator: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    ) {
        let allocator = allocator.const_cast();
        CxxVector::construct(
            field_ptr!(this, entries_),
            (((allocator).clone()).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entries_)));
            }
        });
    }
    pub fn begin(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<std_stacktrace_entry>>,
    ) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).entries_).begin());
        return;
    }
    pub fn end(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<std_stacktrace_entry>>,
    ) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).entries_).end());
        return;
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((*this.upgrade().deref()).entries_).empty();
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((*this.upgrade().deref()).entries_).size();
    }
    pub fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_stacktrace_entry>> {
        let this = this.const_cast();
        return LvalueRef::bind({ ((*this.upgrade().deref()).entries_).element(i) });
    }
    pub fn at(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_stacktrace_entry>> {
        let this = this.const_cast();
        if i >= ({
            std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                this.clone(),
            ))
        }) {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_out_of_range as ZeroInitialization>::zero_init());
                    std_out_of_range::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"basic_stacktrace::at"),
                    );
                    __p
                },
                "out_of_range",
                [
                    ("St12out_of_range", |__p| Box::new(__p)),
                    ("St11logic_error", |__p| {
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
        return LvalueRef::bind({ ((*this.upgrade().deref()).entries_).element(i) });
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>,
    ) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, entries_),
            ((field_ptr!(_a0, entries_)).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entries_)));
            }
        });
    }
}
pub fn to_string_16(__return: Ptr<Vec<i8>>, entry: LvalueRef<Const<std_stacktrace_entry>>) {
    let entry = entry.const_cast();
    {
        std_stacktrace_entry::description(LvalueRef::bind((entry).clone()), __return.clone())
    };
    return;
}
pub fn to_string_17(
    __return: Ptr<Vec<i8>>,
    trace: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
) {
    let trace = trace.const_cast();
    let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_text = DestroyGuard::new(&text);
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < {
            {
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                    (trace).clone(),
                ))
            }
        } {
            'for_body: {
                {
                    let mut __tmp_0 = {
                        {
                            let mut __s = {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                {
                                    to_string_16 ( __v.as_pointer() , LvalueRef ::bind ( (  { std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind((trace ).clone()) , i , ) }   ).const_cast() ) , )
                                };
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            };
                            __s.append_chars(&['\n' as i8]);
                            __s
                        }
                    };
                    (*text.borrow_mut()).append_chars((__tmp_0).chars());
                };
            }
            i.prefix_inc();
        }
    }
    __return.write((*text.borrow_mut()).take_chars());
    return;
}
pub fn operator_shl_18(
    os: LvalueRef<Stream>,
    entry: LvalueRef<Const<std_stacktrace_entry>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let entry = entry.const_cast();
    return LvalueRef::bind({
        let mut __tmp_1 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    to_string_16(__v.as_pointer(), LvalueRef::bind((entry).clone()))
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        os.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_1)));
        (os).clone()
    });
}
pub fn where_19(__return: Ptr<Vec<i8>>) {
    object!(text, Vec<i8>, |text| {
        temporary!(__tmp_3: Value<CxxAllocator<std_stacktrace_entry> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<std_basic_stacktrace_std_allocator_std_stacktrace_entry__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_2, {
                temporary!(__tmp_3 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::current_1(
                    __tmp_2.as_pointer(),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            });
            to_string_17(text.clone(), LvalueRef::bind(__tmp_2.as_pointer()))
        }
    });
    __return.write({
        let mut __bytes =
            (if ((*text.borrow()).len() <= 1) || (((*text.borrow()).len() - 1) > 1_usize) {
                Ptr::<i8>::from_string_literal(b"ok")
            } else {
                Ptr::<i8>::from_string_literal(b"?")
            })
            .to_c_bytes();
        __bytes.push(0);
        __bytes
    });
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        trace,
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1()
    );
    object!(
        now,
        std_basic_stacktrace_std_allocator_std_stacktrace_entry__,
        |now| {
            temporary!(__tmp_4: Value<CxxAllocator<std_stacktrace_entry> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_4 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::current_3(
                    now.clone(),
                    0_usize,
                    5_usize,
                    LvalueRef::bind(__tmp_4.as_pointer()),
                )
            }
        }
    );
    {
        temporary!(__tmp_11: Value<std_basic_stacktrace_std_allocator_std_stacktrace_entry__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        {
                            let mut __tmp_8 = {
                                {
                                    std_basic_stacktrace_std_allocator_std_stacktrace_entry__::empty(
                                        LvalueRef::bind(trace.as_pointer()),
                                    )
                                }
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                            libcc2rs::cout()
                        },
                        {
                            ({
                                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(
                                    LvalueRef::bind(now.as_pointer()),
                                )
                            }) <= 5_usize
                        },
                    ) {
                        (__tmp_7, mut __tmp_9) => {
                            __tmp_7.with_mut(|__v: &mut Stream| __v.put(__tmp_9));
                            (__tmp_7).clone()
                        }
                    },
                    {
                        {
                            temporary!(__tmp_11, std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1(__tmp_11.as_pointer()) );
                            operator_eq_15(
                                LvalueRef::bind(trace.as_pointer()),
                                LvalueRef::bind(__tmp_11.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_6, mut __tmp_10) => {
                        __tmp_6.with_mut(|__v: &mut Stream| __v.put(__tmp_10));
                        (__tmp_6).clone()
                    }
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        {
                            where_19(__v.as_pointer())
                        };
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_5, mut __tmp_12) => {
                    __tmp_5.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_12)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    {
        object!(
            __begin1,
            RandomAccessIterator<std_stacktrace_entry>,
            |__begin1| ({
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::begin(
                    LvalueRef::bind(trace.as_pointer()),
                    __begin1.clone(),
                )
            })
        );
        object!(
            __end1,
            RandomAccessIterator<std_stacktrace_entry>,
            |__end1| ({
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::end(
                    LvalueRef::bind(trace.as_pointer()),
                    __end1.clone(),
                )
            })
        );
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let entry: Ptr<std_stacktrace_entry> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            match (({
                operator_shl_18(
                    LvalueRef::bind(libcc2rs::cout()),
                    LvalueRef::bind((entry).clone()),
                )
            })
            .as_pointer(),)
            {
                (__tmp_13,) => {
                    __tmp_13.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                }
            };
        }
    }
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || {
        {
            std_basic_stacktrace_std_allocator_std_stacktrace_entry__::at(
                LvalueRef::bind(trace.as_pointer()),
                3_usize,
            )
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"out\n")))
                    });
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    let none: Value<std_stacktrace_entry> =
        Rc::new(RefCell::new(<std_stacktrace_entry>::default()));
    {
        match (
            {
                let mut __tmp_15 =
                    { { std_stacktrace_entry::to_bool(LvalueRef::bind(none.as_pointer())) } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_15));
                libcc2rs::cout()
            },
            { { std_stacktrace_entry::source_line(LvalueRef::bind(none.as_pointer())) } },
        ) {
            (__tmp_14, mut __tmp_16) => {
                __tmp_14.with_mut(|__v: &mut Stream| __v.put(__tmp_16));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_18: Value<std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<std_basic_stacktrace_std_allocator_std_stacktrace_entry__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_17 = {
                    ({
                        std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ :: operator_call ( LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(<std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ >::default() )))) , LvalueRef ::bind ( trace .as_pointer() ) , )
                    }) == ({
                        let __object = temporary!(__tmp_19 = Rc::new(RefCell::new(<std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ >::default() )));
                        temporary!(__tmp_20, std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1(__tmp_20.as_pointer()) );
                        std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ :: operator_call ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_20.as_pointer() ) , )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_17));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn current_new_handler_20() -> LvalueRef<FnPtr<fn()>> {
    return LvalueRef::bind(handler_21.with(|v| v.as_pointer()));
}
pub fn get_new_handler_22() -> FnPtr<fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return ({ current_new_handler_20() }).as_pointer().read();
}
thread_local!(
    static handler_21: Value<FnPtr<fn()>> = Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
pub fn throwing_allocator_allocate_23(
    self_: LvalueRef<CxxAllocator<std_stacktrace_entry>>,
    mut n: usize,
) -> Ptr<std_stacktrace_entry> {
    let self_ = self_.as_pointer();
    if n > ((9223372036854775807_usize as u64).wrapping_div(8usize as u64) as usize) {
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
    if n > (((1_usize << 47) as u64).wrapping_div(8usize as u64) as usize) {
        {
            throwing___throw_bad_alloc_24()
        };
    }
    return <CxxAllocator<std_stacktrace_entry> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn throwing___throw_bad_alloc_24() {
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
pub fn throwing_operator_New_5(mut size: usize) -> AnyPtr {
    'loop_: while true {
        let mut p: AnyPtr = if (size >> 47) == 0_usize {
            libcc2rs::c_malloc(if size != 0_usize { size } else { 1_usize })
        } else {
            AnyPtr::default()
        };
        if !((p).is_null()) {
            return (p).clone();
        }
        let mut handler: FnPtr<fn()> = { get_new_handler_22() };
        if (handler).is_null() {
            {
                throwing___throw_bad_alloc_24()
            };
        }
        ({ handler.call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn allocator_operator_EqualEqual_25(
    _a0: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_stacktrace_entry>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_pmr_polymorphic_allocator_std_stacktrace_entry_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_eq_11(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl Cpp17AllocatorDestroy<std_stacktrace_entry>
    for std_pmr_polymorphic_allocator_std_stacktrace_entry_
{
    fn destroy(a: LvalueRef<Self>, p: Ptr<std_stacktrace_entry>) {
        let a = a.as_pointer();
        &({
            Self::destroy_15_class_std_stacktrace_entry(LvalueRef::bind((a).clone()), (p).clone())
        });
    }
}
impl Cpp17Allocator for std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
    type ValueType = std_stacktrace_entry;
    type DifferenceType = isize;
    type SizeType = usize;
    type PropagateOnContainerCopyAssignment = FalseType;
    type PropagateOnContainerMoveAssignment = FalseType;
    type PropagateOnContainerSwap = FalseType;
    type IsAlwaysEqual = FalseType;
    fn allocate(a: LvalueRef<Self>, n: usize) -> Ptr<std_stacktrace_entry> {
        let a = a.as_pointer();
        { Self::allocate(LvalueRef::bind((a).clone()), n) }
    }
    fn deallocate(a: LvalueRef<Self>, p: Ptr<std_stacktrace_entry>, n: usize) {
        let a = a.as_pointer();
        &({ Self::deallocate(LvalueRef::bind((a).clone()), (p).clone(), n) });
    }
    fn select_on_container_copy_construction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        __return
            .write({ Self::select_on_container_copy_construction(LvalueRef::bind((a).clone())) });
    }
}
impl Cpp17AllocatorConstruct<std_stacktrace_entry, (LvalueRef<Const<std_stacktrace_entry>>,)>
    for std_pmr_polymorphic_allocator_std_stacktrace_entry_
{
    fn construct(
        a: LvalueRef<Self>,
        p: Ptr<std_stacktrace_entry>,
        __args: (LvalueRef<Const<std_stacktrace_entry>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        &({
            Self::construct_14_class_std_stacktrace_entry_const_class_std_stacktrace_entry_ref(
                LvalueRef::bind((a).clone()),
                (p).clone(),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn construct_at(
        __return: Ptr<std_stacktrace_entry>,
        a: LvalueRef<Self>,
        __args: (LvalueRef<Const<std_stacktrace_entry>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_pmr_polymorphic_allocator_std_stacktrace_entry_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_pmr_polymorphic_allocator_std_stacktrace_entry_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_stacktrace_entry {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17AllocatorConstruct<std_stacktrace_entry, (RvalueRef<std_stacktrace_entry>,)>
    for std_pmr_polymorphic_allocator_std_stacktrace_entry_
{
    fn construct(
        a: LvalueRef<Self>,
        p: Ptr<std_stacktrace_entry>,
        __args: (RvalueRef<std_stacktrace_entry>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            Self::construct_14_class_std_stacktrace_entry_class_std_stacktrace_entry(
                LvalueRef::bind((a).clone()),
                (p).clone(),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    fn construct_at(
        __return: Ptr<std_stacktrace_entry>,
        a: LvalueRef<Self>,
        __args: (RvalueRef<std_stacktrace_entry>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_stacktrace_entry {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = memory_order_seq_cst_0.with(|_| ());
}
