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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<std_stacktrace_entry>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____ { }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_std_stacktrace_entry_ptr__std_vector_std_stacktrace_entry__std_allocator_std_stacktrace_entry____ { type DifferenceType = isize ; type ValueType = std_stacktrace_entry ; type Pointer = Ptr< std_stacktrace_entry > ; type Reference = LvalueRef<Const<std_stacktrace_entry >>; type IteratorCategory = RandomAccessIteratorTag ; }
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
        let mut value: usize = ({
            std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                (trace).clone(),
            ))
        });
        {
            let mut i: usize = 0_usize;
            'loop_: while ({ i } < {
                ({
                    std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(
                        LvalueRef::bind((trace).clone()),
                    )
                })
            }) {
                'for_body: {
                    value = ( ( ( ( value ) . wrapping_mul ( 31_usize ) as u64 ) ) . wrapping_add ( ( ( { std_stacktrace_entry::native_handle ( LvalueRef::bind((( { std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind((trace ).clone()) , i , ) } ) ).const_cast() ) , ) } ) as u64 ) ) as usize ) ;
                }
                i.prefix_inc();
            }
        }
        return value;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_logic_error {
    fn upcast(__p: Ptr<std_logic_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_logic_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
        })
    }
}
impl Polymorphic for std_logic_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_logic_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return (field_ref!(this, __what).decay());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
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
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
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
impl Upcast<std_logic_error> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_out_of_range> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Upcast<std_exception> for std_out_of_range {
    fn upcast(__p: Ptr<std_out_of_range>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_out_of_range> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_out_of_range> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_out_of_range>(offset_of_field!(std_out_of_range, __base))
        })
    }
}
impl Polymorphic for std_out_of_range {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_out_of_range>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        std_logic_error::constructor_4(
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
        std_logic_error::constructor_5(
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
pub fn operator_eq_0(
    a: LvalueRef<Const<std_stacktrace_entry>>,
    b: LvalueRef<Const<std_stacktrace_entry>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.handle_) } == { b.with(|__s| __s.handle_) });
}
pub fn operator_cmp_1(
    a: LvalueRef<Const<std_stacktrace_entry>>,
    b: LvalueRef<Const<std_stacktrace_entry>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(a.with(|__s| __s.handle_)),
        &(b.with(|__s| __s.handle_)),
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
        return this.with(|__s| __s.handle_);
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.handle_) != 0_usize);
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
pub fn operator_eq_2(
    a: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
    b: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
) -> bool {
    let _noexcept = ::libcc2rs::NoExcept::new();
    let a = a.const_cast();
    let b = b.const_cast();
    if ({
        ({
            std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                (a).clone(),
            ))
        })
    } != {
        ({
            std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                (b).clone(),
            ))
        })
    }) {
        return false;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            ({
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                    (a).clone(),
                ))
            })
        }) {
            'for_body: {
                if !({
                    operator_eq_0 ( LvalueRef ::bind ( (( { std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind((a ).clone()) , i , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind((b ).clone()) , i , ) } ) ).const_cast() ) , )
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
        CxxVector::construct((field_ptr!(this, entries_)), ());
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
            (field_ptr!(this, entries_)),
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
        return LvalueRef::bind(({ ((*this.upgrade().deref()).entries_).element((i)) }));
    }
    pub fn at(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_stacktrace_entry>> {
        let this = this.const_cast();
        if (i
            >= ({
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                    this.clone(),
                ))
            }))
        {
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
        return LvalueRef::bind(({ ((*this.upgrade().deref()).entries_).element((i)) }));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>,
    ) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            (field_ptr!(this, entries_)),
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
pub fn to_string_3(__return: Ptr<Vec<i8>>, entry: LvalueRef<Const<std_stacktrace_entry>>) {
    let entry = entry.const_cast();
    ({ std_stacktrace_entry::description(LvalueRef::bind((entry).clone()), __return.clone()) });
    return;
}
pub fn to_string_4(
    __return: Ptr<Vec<i8>>,
    trace: LvalueRef<Const<std_basic_stacktrace_std_allocator_std_stacktrace_entry__>>,
) {
    let trace = trace.const_cast();
    let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_text = DestroyGuard::new(&text);
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            ({
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(LvalueRef::bind(
                    (trace).clone(),
                ))
            })
        }) {
            'for_body: {
                {
                    let mut __tmp_0 = {
                        {
                            let mut __s = ({
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                ({
                                    to_string_3 ( __v.as_pointer() , LvalueRef ::bind ( (( { std_basic_stacktrace_std_allocator_std_stacktrace_entry__ :: operator_index ( LvalueRef::bind((trace ).clone()) , i , ) } ) ).const_cast() ) , )
                                });
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            });
                            __s.append_chars(&[('\n' as i8)]);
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
pub fn operator_shl_5(
    os: LvalueRef<Stream>,
    entry: LvalueRef<Const<std_stacktrace_entry>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let entry = entry.const_cast();
    return LvalueRef::bind({
        let mut __tmp_1 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({ to_string_3(__v.as_pointer(), LvalueRef::bind((entry).clone())) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        os.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_1))));
        (os).clone()
    });
}
pub fn where_6(__return: Ptr<Vec<i8>>) {
    object!(text, (Vec<i8>), |text| {
        temporary!(__tmp_3: Value<CxxAllocator<std_stacktrace_entry> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<std_basic_stacktrace_std_allocator_std_stacktrace_entry__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2,
                ({
                    temporary!(__tmp_3 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                    std_basic_stacktrace_std_allocator_std_stacktrace_entry__::current_1(
                        __tmp_2.as_pointer(),
                        LvalueRef::bind(__tmp_3.as_pointer()),
                    )
                })
            );
            to_string_4(text.clone(), LvalueRef::bind(__tmp_2.as_pointer()))
        })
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
        (std_basic_stacktrace_std_allocator_std_stacktrace_entry__),
        |now| {
            temporary!(__tmp_4: Value<CxxAllocator<std_stacktrace_entry> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_4 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::current_3(
                    now.clone(),
                    0_usize,
                    5_usize,
                    LvalueRef::bind(__tmp_4.as_pointer()),
                )
            })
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
                                ({
                                    std_basic_stacktrace_std_allocator_std_stacktrace_entry__::empty(
                                        LvalueRef::bind(trace.as_pointer()),
                                    )
                                })
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
                            libcc2rs::cout()
                        },
                        {
                            (({
                                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::size(
                                    LvalueRef::bind(now.as_pointer()),
                                )
                            }) <= 5_usize)
                        },
                    ) {
                        (__tmp_7, mut __tmp_9) => {
                            __tmp_7.with_mut(|__v: &mut Stream| __v.put((__tmp_9)));
                            (__tmp_7).clone()
                        }
                    },
                    {
                        ({
                            temporary!(__tmp_11, std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1(__tmp_11.as_pointer()) );
                            operator_eq_2(
                                LvalueRef::bind(trace.as_pointer()),
                                LvalueRef::bind(__tmp_11.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_6, mut __tmp_10) => {
                        __tmp_6.with_mut(|__v: &mut Stream| __v.put((__tmp_10)));
                        (__tmp_6).clone()
                    }
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({ where_6(__v.as_pointer()) });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_5, mut __tmp_12) => {
                    __tmp_5.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_12))));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    {
        object!(
            __begin1,
            (RandomAccessIterator<std_stacktrace_entry>),
            |__begin1| ({
                std_basic_stacktrace_std_allocator_std_stacktrace_entry__::begin(
                    LvalueRef::bind(trace.as_pointer()),
                    __begin1.clone(),
                )
            })
        );
        object!(
            __end1,
            (RandomAccessIterator<std_stacktrace_entry>),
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
                operator_shl_5(
                    LvalueRef::bind(libcc2rs::cout()),
                    LvalueRef::bind((entry).clone()),
                )
            })
            .as_pointer(),)
            {
                (__tmp_13,) => {
                    __tmp_13.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                }
            };
        }
    }
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || {
        ({
            std_basic_stacktrace_std_allocator_std_stacktrace_entry__::at(
                LvalueRef::bind(trace.as_pointer()),
                3_usize,
            )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"out\n")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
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
                    { ({ std_stacktrace_entry::to_bool(LvalueRef::bind(none.as_pointer())) }) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_15)));
                libcc2rs::cout()
            },
            { ({ std_stacktrace_entry::source_line(LvalueRef::bind(none.as_pointer())) }) },
        ) {
            (__tmp_14, mut __tmp_16) => {
                __tmp_14.with_mut(|__v: &mut Stream| __v.put((__tmp_16)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        temporary!(__tmp_18: Value<std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<std_basic_stacktrace_std_allocator_std_stacktrace_entry__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_17 = {
                    (({
                        std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ :: operator_call ( LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(<std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ >::default() )))) , LvalueRef ::bind ( trace .as_pointer() ) , )
                    }) == ({
                        temporary!(__tmp_20, std_basic_stacktrace_std_allocator_std_stacktrace_entry__::constructor_1(__tmp_20.as_pointer()) );
                        std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ :: operator_call ( LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(<std_hash_std_basic_stacktrace_std_allocator_std_stacktrace_entry___ >::default() )))) , LvalueRef ::bind ( __tmp_20.as_pointer() ) , )
                    }))
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_17)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_stacktrace_entry {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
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
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
