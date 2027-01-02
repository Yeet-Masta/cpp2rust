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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<i8>>,
}
impl std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<i8>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        value: RvalueRef<i8>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        CxxVector::push_back(
            (field!(this, container_).cloned()).bind_lvalue(),
            value.read(),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn back_inserter_0(
    container: LvalueRef<CxxVector<i8>>,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_char__std_allocator_char___> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_char__std_allocator_char___::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind((container).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i8>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i8>>) {
        let base = base.as_pointer();
        Constructor::construct(
            field_ptr!(this, base_),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        Constructor::construct(
            __return.clone(),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i8> {
        let this = this.const_cast();
        object!(position, RandomAccessIterator<i8>, |position| {
            Constructor::construct(
                position.clone(),
                ((field_ptr!(this, base_)).bind_lvalue_const(),),
            )
        });
        PrefixDecrement::prefix_decrement((position.as_pointer()).bind_lvalue()).as_pointer();
        return LvalueRef::bind(
            (Indirection::indirection((position.as_pointer()).bind_lvalue_const())).as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > {
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___
{
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<i8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_ne_1(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal((temporary!(__tmp_0,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_1,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_sub_2(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_3: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_3, {
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , )
            }),
            temporary!(__tmp_5, {
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((a ).clone()) , __tmp_5.as_pointer() , )
            }),
        ) {
            (__tmp_2, __tmp_4) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_2).clone()).bind_lvalue_const(),
                    ((__tmp_4).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct __mbstate_t {
    #[offset(0)]
    pub __count: i32,
    #[offset(4)]
    pub __value: u32,
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_lock {
    #[offset(0)]
    #[byte_size(8)]
    locked_: Ptr<bool>,
}
impl std___cpp2rust_lock {
    pub fn constructor_1(this: Ptr<Self>, locked: LvalueRef<bool>) {
        let locked = locked.as_pointer();
        field!(this, locked_).write((locked).clone());
        'loop_: while ::libcc2rs::atomic_exchange((field!(this, locked_).cloned()).clone(), true) {
            {
                libcc2rs::yield_turn();
                0
            };
        }
    }
}
impl Destructible for std___cpp2rust_lock {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ::libcc2rs::atomic_store((field!(this, locked_).cloned()).clone(), false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_fpos___mbstate_t_ {
    #[offset(0)]
    offset_: i64,
    #[offset(8)]
    #[byte_size(8)]
    state_: __mbstate_t,
}
impl std_fpos___mbstate_t_ {
    pub fn constructor_2(this: Ptr<Self>, mut offset: i64) {
        field!(this, offset_).write(offset);
        field!(this, state_).write(<__mbstate_t>::default());
    }
    pub fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, offset_).read();
    }
    pub fn state_4(this: LvalueRef<Const<Self>>) -> __mbstate_t {
        let this = this.const_cast();
        return field!(this, state_).read();
    }
    pub fn state_5(this: LvalueRef<Self>, mut state: __mbstate_t) {
        let this = this.as_pointer();
        field!(this, state_).write(state);
    }
}
pub fn operator_eq_3(
    a: LvalueRef<Const<std_fpos___mbstate_t_>>,
    b: LvalueRef<Const<std_fpos___mbstate_t_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { { std_fpos___mbstate_t_::to_i64(LvalueRef::bind((a).clone())) } } == {
        { std_fpos___mbstate_t_::to_i64(LvalueRef::bind((b).clone())) }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_bad_cast {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_bad_cast::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base)),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std_bad_cast {
    fn delete_virtual(__p: Ptr<std_bad_cast>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"std::bad_cast");
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_bad_cast>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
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
pub fn __cpp2rust_locale_lock_5() -> LvalueRef<bool> {
    return LvalueRef::bind(locked_6.with(|v| v.as_pointer()));
}
thread_local!(
    pub static none_7: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static ctype_8: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static numeric_9: Value<i32> = Rc::new(RefCell::new(1 << 1));
);
thread_local!(
    pub static collate_10: Value<i32> = Rc::new(RefCell::new(1 << 2));
);
thread_local!(
    pub static time_11: Value<i32> = Rc::new(RefCell::new(1 << 3));
);
thread_local!(
    pub static monetary_12: Value<i32> = Rc::new(RefCell::new(1 << 4));
);
thread_local!(
    pub static messages_13: Value<i32> = Rc::new(RefCell::new(1 << 5));
);
thread_local!(
    pub static all_14: Value<i32> = Rc::new(RefCell::new((1 << 6) - 1));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_locale_facet {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_locale_facet_VTable>,
    #[offset(8)]
    references_: usize,
}
pub struct std_locale_facet_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_locale_facet>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_locale_facet>),
    pub __destroy: fn(Ptr<std_locale_facet>),
}
impl std_locale_facet {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_locale_facet>(c"NSt6locale5facetE"),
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
    };
}
impl std_locale_facet {
    fn delete_virtual(__p: Ptr<std_locale_facet>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_locale_facet {
    fn destroy_virtual(this: LvalueRef<std_locale_facet>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_locale_facet {
    fn constructor_2(this: Ptr<Self>, mut references: usize) {
        field!(this, __vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
        field!(this, references_).write(if references != 0_usize { 1 } else { 0 } as usize);
    }
}
impl Destructible for std_locale_facet {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct std_locale___category {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(16)]
pub struct std_locale_id {
    #[offset(0)]
    index_: usize,
    #[offset(8)]
    category_: i32,
}
impl std_locale_id {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut category: std_locale___category) {
        field!(this, index_).write(0_usize);
        field!(this, category_).write(category.value);
    }
    pub fn __index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_5() }).as_pointer()
            ))
        );
        if field!(this, index_).read() == 0_usize {
            field!(this, index_)
                .write({ *(*last_15.with(Value::clone).borrow_mut()).prefix_inc() });
        }
        return field!(this, index_).read();
    }
    pub fn __get_category(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, category_).read();
    }
}
impl Default for std_locale_id {
    fn default() -> Self {
        {
            std_locale_id {
                index_: 0_usize,
                category_: (0 as i32),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_locale {
    #[offset(0)]
    #[byte_size(8)]
    impl__: Ptr<std___cpp2rust_locale_impl>,
}
impl std_locale {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, impl__).write(Ptr::<std___cpp2rust_locale_impl>::null());
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_16() }).as_pointer();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_5() }).as_pointer()
            ))
        );
        field!(this, impl__).write(field!(global, impl__).cloned());
        {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_locale>>) {
        let other = other.const_cast();
        field!(this, impl__).write(field!(other, impl__).cloned());
        {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub fn constructor_3(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, impl__).write({ std___cpp2rust_locale_impl::make((name).clone()) });
    }
    pub fn constructor_4(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        std_locale::constructor_3(this.clone(), name.decay());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        mut name: Ptr<i8>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_6: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_locale::constructor_7(
                this.clone(),
                LvalueRef::bind((other).clone()),
                LvalueRef::bind(temporary!(
                    __tmp_6,
                    std_locale::constructor_3(__tmp_6.as_pointer(), (name).clone())
                )),
                categories,
            )
        };
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        name: LvalueRef<Const<Vec<i8>>>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        let name = name.const_cast();
        std_locale::constructor_5(
            this.clone(),
            LvalueRef::bind((other).clone()),
            name.decay(),
            categories,
        );
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        one: LvalueRef<Const<std_locale>>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        let one = one.const_cast();
        field!(this, impl__).write({
            let __p = Ptr::alloc(<std___cpp2rust_locale_impl as ZeroInitialization>::zero_init());
            std___cpp2rust_locale_impl::constructor_2(
                __p.clone(),
                LvalueRef::bind(field!(other, impl__).cloned()),
            );
            __p
        });
        {
            std___cpp2rust_locale_impl::replace(
                LvalueRef::bind(field!(this, impl__).cloned()),
                LvalueRef::bind(field!(one, impl__).cloned()),
                categories,
            )
        };
    }
    pub fn operator_ne(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_locale>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return !({
            std_locale::operator_eq(
                LvalueRef::bind((this).clone()),
                LvalueRef::bind((other).clone()),
            )
        });
    }
}
impl CopyAssignable for std_locale {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        std_locale::copy_assign(this.clone(), LvalueRef::bind(src.const_cast()));
        this
    }
}
impl MoveAssignable for std_locale {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        std_locale::copy_assign(this.clone(), LvalueRef::bind(src.as_pointer()));
        this
    }
}
pub fn __cpp2rust_is_classic_17(name: LvalueRef<Const<Vec<i8>>>) -> bool {
    let name = name.const_cast();
    return ((Ptr::<i8>::from_string_literal(b"C")).with_c_str(|__s| {
        (*name.upgrade().deref())[..(*name.upgrade().deref()).len().saturating_sub(1)] == *__s
    })) || ((Ptr::<i8>::from_string_literal(b"POSIX")).with_c_str(|__s| {
        (*name.upgrade().deref())[..(*name.upgrade().deref()).len().saturating_sub(1)] == *__s
    }));
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_c_locale {
    #[offset(0)]
    #[byte_size(8)]
    locale_: Ptr<CLocale>,
    #[offset(8)]
    #[byte_size(8)]
    old_: Ptr<CLocale>,
    #[offset(16)]
    is_valid_: bool,
}
impl std___cpp2rust_c_locale {
    pub fn constructor_1(this: Ptr<Self>, mut category: i32, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        field!(this, locale_).write(Ptr::<CLocale>::null());
        field!(this, old_).write(libcc2rs::c_uselocale(Ptr::<CLocale>::null()));
        field!(this, is_valid_).write(true);
        if (field!(this, old_).cloned() == (<Ptr<CLocale>>::from_int((-1_i64) as usize)))
            && ({
                basic_string_operator_EqualEqual_18(
                    libcc2rs::c_setlocale(category, Ptr::<i8>::null()),
                    LvalueRef::bind((name).clone()),
                )
            })
        {
            return;
        }
        let __rhs = libcc2rs::c_duplocale(field!(this, old_).cloned());
        field!(this, locale_).write(__rhs);
        let mut changed: Ptr<CLocale> = libcc2rs::c_newlocale(
            if category == 6 {
                (((((((((((1 << 0) | (1 << 1)) | (1 << 2)) | (1 << 3)) | (1 << 4)) | (1 << 5))
                    | (1 << 7))
                    | (1 << 8))
                    | (1 << 9))
                    | (1 << 10))
                    | (1 << 11))
                    | (1 << 12)
            } else {
                1 << category
            },
            name.decay(),
            field!(this, locale_).cloned(),
        );
        field!(this, is_valid_).write(!((changed).is_null()));
        if field!(this, is_valid_).read() {
            field!(this, locale_).write((changed).clone());
        }
        libcc2rs::c_uselocale(field!(this, locale_).cloned());
    }
    pub fn is_valid(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, is_valid_).read();
    }
}
impl Destructible for std___cpp2rust_c_locale {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, locale_).cloned()).is_null()) {
            libcc2rs::c_uselocale(field!(this, old_).cloned());
            libcc2rs::c_freelocale(field!(this, locale_).cloned());
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct std___cpp2rust_locale_facet {
    #[offset(0)]
    #[byte_size(8)]
    pub facet: Ptr<std_locale_facet>,
    #[offset(8)]
    pub category: i32,
    #[offset(12)]
    pub is_made: bool,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(64)]
pub struct std___cpp2rust_locale_impl {
    #[offset(0)]
    pub references: usize,
    #[offset(8)]
    pub is_named: bool,
    #[offset(16)]
    #[byte_size(24)]
    pub facets: CxxVector<std___cpp2rust_locale_facet>,
    #[offset(40)]
    #[byte_size(24)]
    pub names: CxxVector<Vec<i8>>,
}
impl std___cpp2rust_locale_impl {
    pub fn constructor_1(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        field!(this, references).write(1_usize);
        field!(this, is_named).write(true);
        CxxVector::construct(field_ptr!(this, facets), (64_usize,));
        CxxVector::construct(
            field_ptr!(this, names),
            (7_usize, ((name).clone()).bind_lvalue_const()),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_locale_impl>>) {
        let other = other.const_cast();
        field!(this, references).write(1_usize);
        field!(this, is_named).write(field!(other, is_named).read());
        CxxVector::construct(field_ptr!(this, facets), ());
        CxxVector::construct(
            field_ptr!(this, names),
            ((field_ptr!(other, names)).bind_lvalue_const(),),
        );
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_5() }).as_pointer()
            ))
        );
        CopyAssignable::copy_assign(
            (field_ptr!(this, facets)).bind_lvalue(),
            (field_ptr!(other, facets)).bind_lvalue_const(),
        )
        .as_pointer();
        {
            let __begin2: Value<RandomAccessIterator<std___cpp2rust_locale_facet>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).facets).begin()));
            let __end2: Value<RandomAccessIterator<std___cpp2rust_locale_facet>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).facets).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let it: Ptr<std___cpp2rust_locale_facet> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                {
                    std___cpp2rust_locale_impl::acquire(field!(it, facet).cloned())
                };
            }
        }
    }
    pub fn acquire(mut facet: Ptr<std_locale_facet>) {
        if !((facet).is_null()) {
            {
                let __p = field_ptr!(facet, references_);
                let __a = 1_usize;
                ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
            };
        }
    }
    pub fn release(mut facet: Ptr<std_locale_facet>) {
        if (!((facet).is_null()))
            && ({
                let __p = field_ptr!(facet, references_);
                let __a = 1_usize;
                ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_sub(__a)).1
            } == 0_usize)
        {
            {
                let __p = (facet).clone();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
        }
    }
    pub fn set(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: Ptr<std_locale_facet>,
        mut category: i32,
        mut is_made: bool,
    ) {
        let this = this.as_pointer();
        if index >= ((*this.upgrade().deref()).facets).size() {
            CxxVector::resize(
                (field_ptr!(this, facets)).bind_lvalue(),
                (index).wrapping_add(1_usize),
            );
        }
        ({ std___cpp2rust_locale_impl::acquire((facet).clone()) });
        let mut old: Ptr<std_locale_facet> =
            field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned();
        let __rhs = (facet).clone();
        field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).write(__rhs);
        let __rhs = category;
        field!(
            { ((*this.upgrade().deref()).facets).element(index) },
            category
        )
        .write(__rhs);
        let __rhs = is_made;
        field!(
            { ((*this.upgrade().deref()).facets).element(index) },
            is_made
        )
        .write(__rhs);
        {
            std___cpp2rust_locale_impl::release((old).clone())
        };
    }
    pub fn add(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: Ptr<std_locale_facet>,
        mut category: i32,
    ) -> Ptr<std_locale_facet> {
        let this = this.as_pointer();
        {
            std___cpp2rust_locale_impl::acquire((facet).clone())
        };
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    ({ __cpp2rust_locale_lock_5() }).as_pointer()
                ))
            );
            if index >= ((*this.upgrade().deref()).facets).size() {
                CxxVector::resize(
                    (field_ptr!(this, facets)).bind_lvalue(),
                    (index).wrapping_add(1_usize),
                );
            }
            if (field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned())
                .is_null()
            {
                let __rhs = (facet).clone();
                field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).write(__rhs);
                let __rhs = category;
                field!(
                    { ((*this.upgrade().deref()).facets).element(index) },
                    category
                )
                .write(__rhs);
                field!(
                    { ((*this.upgrade().deref()).facets).element(index) },
                    is_made
                )
                .write(true);
                return facet;
            }
        }
        ({ std___cpp2rust_locale_impl::release((facet).clone()) });
        return { std___cpp2rust_locale_impl::find(LvalueRef::bind(this.clone()), index) };
    }
    pub fn find(this: LvalueRef<Const<Self>>, mut index: usize) -> Ptr<std_locale_facet> {
        let this = this.const_cast();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_5() }).as_pointer()
            ))
        );
        return if index < ((*this.upgrade().deref()).facets).size() {
            field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).cloned()
        } else {
            Ptr::<std_locale_facet>::null()
        };
    }
    pub fn replace(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
        mut categories: i32,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        object!(
            copy,
            std___cpp2rust_locale_impl::constructor_2(LvalueRef::bind((other).clone()))
        );
        {
            let mut i: usize = 1_usize;
            'loop_: while i < ((*this.upgrade().deref()).facets).size() {
                'for_body: {
                    if (field!({ ((*this.upgrade().deref()).facets).element(i) }, category).read()
                        & categories)
                        != 0
                    {
                        {
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this.clone()),
                                i,
                                Ptr::<std_locale_facet>::null(),
                                0 as i32,
                                false,
                            )
                        };
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 1_usize;
            'loop_: while i < ((*copy.borrow()).facets).size() {
                'for_body: {
                    if (field!({ ((*copy.borrow()).facets).element(i) }, category).read()
                        & categories)
                        != 0
                    {
                        {
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this.clone()),
                                i,
                                field!({ ((*copy.borrow()).facets).element(i) }, facet).cloned(),
                                field!({ ((*copy.borrow()).facets).element(i) }, category).read(),
                                field!({ ((*copy.borrow()).facets).element(i) }, is_made).read(),
                            )
                        };
                    }
                }
                i.prefix_inc();
            }
        }
        field!(this, is_named)
            .write((field!(this, is_named).read()) && (field!(other, is_named).read()));
        {
            let mut i: i32 = 0;
            'loop_: while i < 6 {
                'for_body: {
                    if (categories & (1 << i)) != 0 {
                        match (
                            { ((*other.upgrade().deref()).names).element(i as usize) },
                            { ((*this.upgrade().deref()).names).element(i as usize) },
                        ) {
                            (__tmp_7, __tmp_8) => {
                                __tmp_8.write({ (*__tmp_7.upgrade().deref()).clone() });
                            }
                        };
                    }
                }
                i.prefix_inc();
            }
        }
    }
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let mut same: bool = true;
        {
            let __begin2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).names).begin()));
            let __end2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*this.upgrade().deref()).names).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let it: Ptr<Vec<i8>> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .const_cast();
                same = (same)
                    && ((&(*it.upgrade().deref()))
                        == (&(*({ ((*this.upgrade().deref()).names).element(0_usize) })
                            .upgrade()
                            .deref())));
            }
        }
        if (!(field!(this, is_named).read())) || (same) {
            __return.write(if field!(this, is_named).read() {
                (*({ ((*this.upgrade().deref()).names).element(0_usize) })
                    .upgrade()
                    .deref())
                .clone()
            } else {
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"*")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }
            });
            return;
        }
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: i32 = 0;
            'loop_: while i < 12 {
                'for_body: {
                    if i != 0 {
                        {
                            (*result.borrow_mut()).append_chars(&[';' as i8]);
                        };
                    }
                    {
                        let mut __tmp_9 = {
                            {
                                let __idx0 = (i) as usize;
                                kinds_19.with(|rc| rc.borrow()[__idx0].clone())
                            }
                        };
                        let __s = (__tmp_9).to_c_bytes();
                        (*result.borrow_mut()).append_chars(&__s);
                    };
                    {
                        (*result.borrow_mut()).append_chars(&['=' as i8]);
                    };
                    {
                        let mut __tmp_10 = {
                            (*({
                                ((*this.upgrade().deref()).names).element(if i < 6 {
                                    {
                                        let __idx0 = (i) as usize;
                                        order_20.with(|rc| rc.borrow()[__idx0])
                                    }
                                } else {
                                    6
                                }
                                    as usize)
                            })
                            .upgrade()
                            .deref())
                            .clone()
                        };
                        (*result.borrow_mut()).append_chars((__tmp_10).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    pub fn make(mut name: Ptr<i8>) -> Ptr<std___cpp2rust_locale_impl> {
        if (name).is_null() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                    std_runtime_error::constructor_2(
                        __p.clone(),
                        Ptr::<i8>::from_string_literal(b"locale::locale null not valid"),
                    );
                    __p
                },
                "runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                    }),
                ],
            );
        }
        let text: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (name).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_text = DestroyGuard::new(&text);
        let mut impl_: Ptr<std___cpp2rust_locale_impl> = {
            let __p = Ptr::alloc(<std___cpp2rust_locale_impl as ZeroInitialization>::zero_init());
            std___cpp2rust_locale_impl::constructor_1(
                __p.clone(),
                LvalueRef::bind(text.as_pointer()),
            );
            __p
        };
        if (*text.borrow()).len() <= 1 {
            object!(other, Vec<i8>, |other| {
                temporary!(__tmp_11: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_11 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        other.clone(),
                        Ptr::<i8>::from_string_literal(b"LANG"),
                        LvalueRef::bind(__tmp_11.as_pointer()),
                    )
                }
            });
            object!(any, Vec<i8>, |any| {
                temporary!(__tmp_12: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_12 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        any.clone(),
                        Ptr::<i8>::from_string_literal(b"LC_ALL"),
                        LvalueRef::bind(__tmp_12.as_pointer()),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while i < 7 {
                    'for_body: {
                        {
                            temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            match (
                                temporary!(
                                    __tmp_14,
                                    if !((*any.borrow()).len() <= 1) {
                                        (__tmp_14.as_pointer()).write((*any.borrow()).clone());
                                    } else {
                                        if i < 6 {
                                            {
                                                std___cpp2rust_locale_impl::environment(
                                                    __tmp_14.as_pointer(),
                                                    {
                                                        let __idx0 = (i) as usize;
                                                        kinds_21
                                                            .with(|rc| rc.borrow()[__idx0].clone())
                                                    },
                                                    LvalueRef::bind(other.as_pointer()),
                                                )
                                            };
                                        } else {
                                            (__tmp_14.as_pointer())
                                                .write((*other.borrow()).clone());
                                        };
                                    }
                                ),
                                { ((*impl_.upgrade().deref()).names).element(i as usize) },
                            ) {
                                (__tmp_13, __tmp_15) => {
                                    __tmp_15.write(
                                        __tmp_13.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                    );
                                }
                            }
                        };
                    }
                    i.prefix_inc();
                }
            }
        } else if (*text.borrow()).find_chars(&['=' as i8], 0_usize) != usize::MAX {
            {
                let mut i: i32 = 0;
                'loop_: while i < 6 {
                    'for_body: {
                        let mut begin: usize = {
                            temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            (*text.borrow()).find_chars(
                                (*temporary!(
                                    __tmp_16 = Rc::new(RefCell::new({
                                        let mut __tmp2 = {
                                            let mut __bytes = ({
                                                let __idx0 = (i) as usize;
                                                kinds_21.with(|rc| rc.borrow()[__idx0].clone())
                                            })
                                            .to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        };
                                        __tmp2.pop();
                                        (Ptr::<i8>::from_string_literal(b"="))
                                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    }))
                                )
                                .upgrade()
                                .deref())
                                .chars(),
                                0_usize,
                            )
                        };
                        if begin != usize::MAX {
                            begin = ((*text.borrow()).find_chars(&['=' as i8], begin))
                                .wrapping_add(1_usize);
                            let mut end: usize = (*text.borrow()).find_chars(&[';' as i8], begin);
                            {
                                temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                match (
                                    temporary!(
                                        __tmp_18 = Rc::new(RefCell::new({
                                            let mut __tmp1 = (*text.borrow())[(begin)
                                                ..::std::cmp::min(
                                                    (begin).saturating_add(if end == usize::MAX {
                                                        usize::MAX
                                                    } else {
                                                        (end).wrapping_sub(begin)
                                                    }),
                                                    (*text.borrow()).len().saturating_sub(1),
                                                )]
                                                .to_vec();
                                            __tmp1.push(0);
                                            __tmp1
                                        }))
                                    ),
                                    { ((*impl_.upgrade().deref()).names).element(i as usize) },
                                ) {
                                    (__tmp_17, __tmp_19) => {
                                        __tmp_19.write(
                                            __tmp_17.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                        );
                                    }
                                }
                            };
                        }
                    }
                    i.prefix_inc();
                }
            }
            match ({ ((*impl_.upgrade().deref()).names).element(0_usize) }, {
                ((*impl_.upgrade().deref()).names).element(6_usize)
            }) {
                (__tmp_20, __tmp_21) => {
                    __tmp_21.write({ (*__tmp_20.upgrade().deref()).clone() });
                }
            };
        }
        {
            let __begin2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*impl_.upgrade().deref()).names).begin()));
            let __end2: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(((*impl_.upgrade().deref()).names).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let it: Ptr<Vec<i8>> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                if { __cpp2rust_is_classic_17(LvalueRef::bind((it).clone())) } {
                    {
                        let __s = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                        it.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                    };
                } else if {
                    temporary!(__tmp_22: Value<std___cpp2rust_c_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        std___cpp2rust_c_locale::is_valid(LvalueRef::bind(temporary!(
                            __tmp_22,
                            std___cpp2rust_c_locale::constructor_1(
                                __tmp_22.as_pointer(),
                                6,
                                LvalueRef::bind((it).clone())
                            )
                        )))
                    })
                } {
                    {
                        let __p = (impl_).clone();
                        if !__p.is_null() {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                            __p.delete();
                        }
                    };
                    ::libcc2rs::throw(
                        {
                            let __p =
                                Ptr::alloc(<std_runtime_error as ZeroInitialization>::zero_init());
                            std_runtime_error::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(
                                    b"locale::facet::_S_create_c_locale name not valid",
                                ),
                            );
                            __p
                        },
                        "runtime_error",
                        [
                            ("St13runtime_error", |__p| Box::new(__p)),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                        ],
                    );
                }
            }
        }
        return impl_;
    }
    fn environment(
        __return: Ptr<Vec<i8>>,
        mut variable: Ptr<i8>,
        other: LvalueRef<Const<Vec<i8>>>,
    ) {
        let other = other.const_cast();
        let mut value: Ptr<i8> = {
            use ::std::os::unix::ffi::OsStrExt;
            match (variable)
                .with_c_bytes(|__name| ::std::env::var_os(::std::ffi::OsStr::from_bytes(__name)))
            {
                Some(__val) => Ptr::<i8>::alloc_c_str(__val.as_bytes()),
                None => Ptr::null(),
            }
        };
        __return.write(
            if (!((value).is_null())) && (((value.read()) as i32) != (('\0' as i8) as i32)) {
                {
                    let mut __bytes = (value).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }
            } else {
                (*other.upgrade().deref()).clone()
            },
        );
        return;
    }
}
impl Destructible for std___cpp2rust_locale_impl {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).facets).size() {
                'for_body: {
                    {
                        std___cpp2rust_locale_impl::set(
                            LvalueRef::bind(this.clone()),
                            i,
                            Ptr::<std_locale_facet>::null(),
                            0 as i32,
                            false,
                        )
                    };
                }
                i.prefix_inc();
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, names)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, facets)));
    }
}
impl std_locale {
    pub fn classic() -> LvalueRef<Const<std_locale>> {
        let _ = classic_22.with(|_| ());
        return LvalueRef::bind(classic_22.with(|v| v.as_pointer()));
    }
}
pub fn __cpp2rust_global_locale_16() -> LvalueRef<std_locale> {
    let _ = global_23.with(|_| ());
    return LvalueRef::bind(global_23.with(|v| v.as_pointer()));
}
impl Destructible for std_locale {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_sub(__a)).1
        } == 0_usize
        {
            {
                let __p = field!(this, impl__).cloned();
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        }
    }
}
impl std_locale {
    pub fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_locale>>,
    ) -> LvalueRef<Const<std_locale>> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __p = field_ptr!(field!(other, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_add(__a));
        };
        if {
            let __p = field_ptr!(field!(this, impl__).cloned(), references);
            let __a = 1_usize;
            ::libcc2rs::atomic_update(__p, |__v: usize| __v.wrapping_sub(__a)).1
        } == 0_usize
        {
            {
                let __p = field!(this, impl__).cloned();
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        }
        field!(this, impl__).write(field!(other, impl__).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl std_locale {
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std___cpp2rust_locale_impl::name(
                LvalueRef::bind(field!(this, impl__).cloned()),
                __return.clone(),
            )
        };
        return;
    }
}
impl std_locale {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_locale>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ field!(this, impl__).cloned() } == { field!(other, impl__).cloned() })
            || ((field!(field!(this, impl__).cloned(), is_named).read())
                && (field!(field!(other, impl__).cloned(), is_named).read())
                && (Cpp17EqualityComparable::is_equal(
                    (field_ptr!(field!(this, impl__).cloned(), names)).bind_lvalue_const(),
                    (field_ptr!(field!(other, impl__).cloned(), names)).bind_lvalue_const(),
                )));
    }
}
impl std_locale {
    pub fn global(__return: Ptr<std_locale>, loc: LvalueRef<Const<std_locale>>) {
        let loc = loc.const_cast();
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_16() }).as_pointer();
        let old: Ptr<std_locale> = __return.clone();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind((loc).clone()));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    ({ __cpp2rust_locale_lock_5() }).as_pointer()
                ))
            );
            swap(
                (field_ptr!(global, impl__)).bind_lvalue(),
                (field_ptr!(old, impl__)).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_24, {
                std_locale::name(LvalueRef::bind((loc).clone()), __tmp_24.as_pointer())
            }),)
            {
                (__tmp_23,) => (Ptr::<i8>::from_string_literal(b"*")).with_c_str(|__s| {
                    (*__tmp_23.upgrade().deref())
                        [..(*__tmp_23.upgrade().deref()).len().saturating_sub(1)]
                        != *__s
                }),
            }
        } {
            {
                temporary!(__tmp_25: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                libcc2rs::c_setlocale(
                    6,
                    temporary!(__tmp_25, {
                        std_locale::name(LvalueRef::bind((loc).clone()), __tmp_25.as_pointer())
                    })
                    .decay(),
                )
            };
        }
        _returned_old.release();
        return;
    }
}
impl std_locale {
    pub fn __find(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
    ) -> Ptr<std_locale_facet> {
        let this = this.const_cast();
        let which = which.const_cast();
        return {
            std___cpp2rust_locale_impl::find(LvalueRef::bind(field!(this, impl__).cloned()), {
                std_locale_id::__index(LvalueRef::bind((which).clone()))
            })
        };
    }
}
impl std_locale {
    pub fn __install(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut added: Ptr<std_locale_facet>,
    ) {
        let this = this.const_cast();
        let which = which.const_cast();
        {
            std___cpp2rust_locale_impl::set(
                LvalueRef::bind(field!(this, impl__).cloned()),
                { std_locale_id::__index(LvalueRef::bind((which).clone())) },
                (added).clone(),
                { std_locale_id::__get_category(LvalueRef::bind((which).clone())) },
                false,
            )
        };
    }
}
impl std_locale {
    pub fn __add(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut made: Ptr<std_locale_facet>,
    ) -> Ptr<std_locale_facet> {
        let this = this.const_cast();
        let which = which.const_cast();
        return {
            std___cpp2rust_locale_impl::add(
                LvalueRef::bind(field!(this, impl__).cloned()),
                { std_locale_id::__index(LvalueRef::bind((which).clone())) },
                made,
                { std_locale_id::__get_category(LvalueRef::bind((which).clone())) },
            )
        };
    }
}
impl std_locale {
    pub fn __name_of(this: LvalueRef<Const<Self>>, mut category: i32) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        let mut index: i32 = 0;
        'loop_: while (category >> index) != 1 {
            index.prefix_inc();
        }
        return LvalueRef::bind({
            ((*field!(this, impl__).cloned().upgrade().deref()).names).element(index as usize)
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_standard_facet_std_codecvt_char__char__std_mbstate_t__ {}
impl std___cpp2rust_standard_facet_std_codecvt_char__char__std_mbstate_t__ {
    pub fn make(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_codecvt_char__char____mbstate_t_> {
        let loc = loc.const_cast();
        let name: Ptr<Vec<i8>> =
            ({ std_locale::__name_of(LvalueRef::bind((loc).clone()), 1 as i32) }).const_cast();
        if { __cpp2rust_is_classic_17(LvalueRef::bind((name).clone())) } {
            return {
                let __p = Ptr::alloc(
                    <std_codecvt_char__char____mbstate_t_ as ZeroInitialization>::zero_init(),
                );
                std_codecvt_char__char____mbstate_t_::constructor_1(__p.clone(), 0_usize);
                __p
            };
        }
        return ({
            let __p = Ptr::alloc(
                <std_codecvt_byname_char__char____mbstate_t_ as ZeroInitialization>::zero_init(),
            );
            std_codecvt_byname_char__char____mbstate_t_::constructor_2(
                __p.clone(),
                LvalueRef::bind((name).clone()),
                0_usize,
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_standard_facet_std_ctype_char__ {}
impl std___cpp2rust_standard_facet_std_ctype_char__ {
    pub fn make(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_char_> {
        let loc = loc.const_cast();
        let name: Ptr<Vec<i8>> =
            ({ std_locale::__name_of(LvalueRef::bind((loc).clone()), 1 as i32) }).const_cast();
        if { __cpp2rust_is_classic_17(LvalueRef::bind((name).clone())) } {
            return {
                let __p = Ptr::alloc(<std_ctype_char_ as ZeroInitialization>::zero_init());
                std_ctype_char_::constructor_1(__p.clone(), Ptr::<u16>::null(), false, 0_usize);
                __p
            };
        }
        return ({
            let __p = Ptr::alloc(<std_ctype_byname_char_ as ZeroInitialization>::zero_init());
            std_ctype_byname_char_::constructor_2(
                __p.clone(),
                LvalueRef::bind((name).clone()),
                0_usize,
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_standard_facet_std_numpunct_char__ {}
impl std___cpp2rust_standard_facet_std_numpunct_char__ {
    pub fn make(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_numpunct_char_> {
        let loc = loc.const_cast();
        let name: Ptr<Vec<i8>> =
            ({ std_locale::__name_of(LvalueRef::bind((loc).clone()), 2 as i32) }).const_cast();
        if { __cpp2rust_is_classic_17(LvalueRef::bind((name).clone())) } {
            return {
                let __p = Ptr::alloc(<std_numpunct_char_ as ZeroInitialization>::zero_init());
                std_numpunct_char_::constructor_1(__p.clone(), 0_usize);
                __p
            };
        }
        return ({
            let __p = Ptr::alloc(<std_numpunct_byname_char_ as ZeroInitialization>::zero_init());
            std_numpunct_byname_char_::constructor_2(
                __p.clone(),
                LvalueRef::bind((name).clone()),
                0_usize,
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____
{}
impl std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____ { pub fn make ( _a0: LvalueRef<Const<std_locale >>, ) -> Ptr< std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ > { let _a0 = _a0.const_cast(); return { let __p = Ptr::alloc(<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  as ZeroInitialization>::zero_init()); std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::constructor_1(__p.clone(), 0_usize ) ;
__p } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_standard_facet_std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____
{}
impl std___cpp2rust_standard_facet_std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____ { pub fn make ( _a0: LvalueRef<Const<std_locale >>, ) -> Ptr< std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ > { let _a0 = _a0.const_cast(); return { let __p = Ptr::alloc(<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___  as ZeroInitialization>::zero_init()); std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::constructor_1(__p.clone(), 0_usize ) ;
__p } ;
} }
pub fn __cpp2rust_find_facet_24(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_25.with(|v| v.as_pointer())),
        )
    };
    if (found).is_null() {
        found = ({
            std___cpp2rust_standard_facet_std_ctype_char__::make(LvalueRef::bind((loc).clone()))
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
        if (found).is_null() {
            return Ptr::<std_ctype_char_>::null();
        }
        found = {
            std_locale::__add(
                LvalueRef::bind((loc).clone()),
                LvalueRef::bind(id_25.with(|v| v.as_pointer())),
                (found).clone(),
            )
        };
    }
    return {
        let __p = found;
        if __p.is_null() {
            Ptr::<std_ctype_char_>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<std_ctype_char_>())
                .map_or(Ptr::<std_ctype_char_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
        }
    };
}
pub fn __cpp2rust_find_facet_26(
    loc: LvalueRef<Const<std_locale>>,
) -> Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_27.with(|v| v.as_pointer())),
        )
    };
    if (found).is_null() {
        found = (  { std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( (loc ).clone() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
        if (found).is_null() {
            return Ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>::null() ;
        }
        found = {
            std_locale::__add(
                LvalueRef::bind((loc).clone()),
                LvalueRef::bind(id_27.with(|v| v.as_pointer())),
                (found).clone(),
            )
        };
    }
    return {
        let __p = found;
        if __p.is_null() {
            Ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>()).map_or(Ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>::null(), |__r| *__r.downcast().unwrap())
        }
    };
}
pub fn __cpp2rust_find_facet_28(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_numpunct_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_29.with(|v| v.as_pointer())),
        )
    };
    if (found).is_null() {
        found = ({
            std___cpp2rust_standard_facet_std_numpunct_char__::make(LvalueRef::bind((loc).clone()))
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
        if (found).is_null() {
            return Ptr::<std_numpunct_char_>::null();
        }
        found = {
            std_locale::__add(
                LvalueRef::bind((loc).clone()),
                LvalueRef::bind(id_29.with(|v| v.as_pointer())),
                (found).clone(),
            )
        };
    }
    return {
        let __p = found;
        if __p.is_null() {
            Ptr::<std_numpunct_char_>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<std_numpunct_char_>())
                .map_or(Ptr::<std_numpunct_char_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
        }
    };
}
pub fn __cpp2rust_find_facet_30(
    loc: LvalueRef<Const<std_locale>>,
) -> Ptr<std_codecvt_char__char____mbstate_t_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_31.with(|v| v.as_pointer())),
        )
    };
    if (found).is_null() {
        found = ({
            std___cpp2rust_standard_facet_std_codecvt_char__char__std_mbstate_t__::make(
                LvalueRef::bind((loc).clone()),
            )
        })
        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        if (found).is_null() {
            return Ptr::<std_codecvt_char__char____mbstate_t_>::null();
        }
        found = {
            std_locale::__add(
                LvalueRef::bind((loc).clone()),
                LvalueRef::bind(id_31.with(|v| v.as_pointer())),
                (found).clone(),
            )
        };
    }
    return {
        let __p = found;
        if __p.is_null() {
            Ptr::<std_codecvt_char__char____mbstate_t_>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(
                __p.clone(),
                ::std::any::TypeId::of::<std_codecvt_char__char____mbstate_t_>(),
            )
            .map_or(Ptr::<std_codecvt_char__char____mbstate_t_>::null(), |__r| {
                *__r.downcast().unwrap()
            })
        }
    };
}
pub fn __cpp2rust_find_facet_32(
    loc: LvalueRef<Const<std_locale>>,
) -> Ptr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_33.with(|v| v.as_pointer())),
        )
    };
    if (found).is_null() {
        found = (  { std___cpp2rust_standard_facet_std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( (loc ).clone() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
        if (found).is_null() {
            return Ptr::<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>::null() ;
        }
        found = {
            std_locale::__add(
                LvalueRef::bind((loc).clone()),
                LvalueRef::bind(id_33.with(|v| v.as_pointer())),
                (found).clone(),
            )
        };
    }
    return {
        let __p = found;
        if __p.is_null() {
            Ptr::<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>::null()
        } else {
            let __p = __p.clone();
            let __f = __p.with(|__s| __s.__vptr).get().__cast;
            __f(__p.clone(), ::std::any::TypeId::of::<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>()).map_or(Ptr::<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>::null(), |__r| *__r.downcast().unwrap())
        }
    };
}
pub fn use_facet_34(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_ctype_char_> =
        { __cpp2rust_find_facet_24(LvalueRef::bind((loc).clone())) };
    if (found).is_null() {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
                std_bad_cast::constructor_1(__p.clone());
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    return LvalueRef::bind(found);
}
pub fn use_facet_35(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> =
        { __cpp2rust_find_facet_26(LvalueRef::bind((loc).clone())) };
    if (found).is_null() {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
                std_bad_cast::constructor_1(__p.clone());
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    return LvalueRef::bind(found);
}
pub fn use_facet_36(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_numpunct_char_> =
        { __cpp2rust_find_facet_28(LvalueRef::bind((loc).clone())) };
    if (found).is_null() {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
                std_bad_cast::constructor_1(__p.clone());
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    return LvalueRef::bind(found);
}
pub fn use_facet_37(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_codecvt_char__char____mbstate_t_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_codecvt_char__char____mbstate_t_> =
        { __cpp2rust_find_facet_30(LvalueRef::bind((loc).clone())) };
    if (found).is_null() {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
                std_bad_cast::constructor_1(__p.clone());
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    return LvalueRef::bind(found);
}
pub fn use_facet_38(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___> =
        { __cpp2rust_find_facet_32(LvalueRef::bind((loc).clone())) };
    if (found).is_null() {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_bad_cast as ZeroInitialization>::zero_init());
                std_bad_cast::constructor_1(__p.clone());
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
            ],
        );
    }
    return LvalueRef::bind(found);
}
thread_local!(
    static locked_6: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    static last_15: Value<usize> = Rc::new(RefCell::new(0_usize));
);
thread_local!(
    static kinds_19: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"LC_CTYPE"),
        Ptr::<i8>::from_string_literal(b"LC_NUMERIC"),
        Ptr::<i8>::from_string_literal(b"LC_TIME"),
        Ptr::<i8>::from_string_literal(b"LC_COLLATE"),
        Ptr::<i8>::from_string_literal(b"LC_MONETARY"),
        Ptr::<i8>::from_string_literal(b"LC_MESSAGES"),
        Ptr::<i8>::from_string_literal(b"LC_PAPER"),
        Ptr::<i8>::from_string_literal(b"LC_NAME"),
        Ptr::<i8>::from_string_literal(b"LC_ADDRESS"),
        Ptr::<i8>::from_string_literal(b"LC_TELEPHONE"),
        Ptr::<i8>::from_string_literal(b"LC_MEASUREMENT"),
        Ptr::<i8>::from_string_literal(b"LC_IDENTIFICATION"),
    ])));
);
thread_local!(
    static order_20: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 3, 2, 4, 5])));
);
thread_local!(
    static kinds_21: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"LC_CTYPE"),
        Ptr::<i8>::from_string_literal(b"LC_NUMERIC"),
        Ptr::<i8>::from_string_literal(b"LC_COLLATE"),
        Ptr::<i8>::from_string_literal(b"LC_TIME"),
        Ptr::<i8>::from_string_literal(b"LC_MONETARY"),
        Ptr::<i8>::from_string_literal(b"LC_MESSAGES"),
    ])));
);
thread_local!(
    static classic_22: Value<std_locale> = {
        let __static: Value<std_locale> = {
            let __v: Value<std_locale> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_locale::constructor_3(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"C"));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                classic_22.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static global_23: Value<std_locale> = {
        let __static: Value<std_locale> = {
            let __v: Value<std_locale> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_locale::constructor_2(
                __v.as_pointer(),
                LvalueRef::bind(({ std_locale::classic() }).const_cast()),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                global_23.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub type std_codecvt_base_result = u32;
pub const std_codecvt_base_result_ok: std_codecvt_base_result = 0;
pub const std_codecvt_base_result_partial: std_codecvt_base_result = 1;
pub const std_codecvt_base_result_error: std_codecvt_base_result = 2;
pub const std_codecvt_base_result_noconv: std_codecvt_base_result = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_codecvt_base {}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_codecvt_char__char____mbstate_t_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_locale_facet,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: std_codecvt_base,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_codecvt_char__char____mbstate_t__VTable>,
}
pub struct std___cpp2rust_codecvt_char__char____mbstate_t__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_codecvt_char__char____mbstate_t_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub do_out: fn(
        LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
        LvalueRef<__mbstate_t>,
        Ptr<i8>,
        Ptr<i8>,
        LvalueRef<Ptr<i8>>,
        Ptr<i8>,
        Ptr<i8>,
        LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result,
    pub do_unshift: fn(
        LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
        LvalueRef<__mbstate_t>,
        Ptr<i8>,
        Ptr<i8>,
        LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result,
    pub do_in: fn(
        LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
        LvalueRef<__mbstate_t>,
        Ptr<i8>,
        Ptr<i8>,
        LvalueRef<Ptr<i8>>,
        Ptr<i8>,
        Ptr<i8>,
        LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result,
    pub do_encoding: fn(LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>) -> i32,
    pub do_always_noconv:
        fn(LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>) -> bool,
    pub do_length: fn(
        LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
        LvalueRef<__mbstate_t>,
        Ptr<i8>,
        Ptr<i8>,
        usize,
    ) -> i32,
    pub do_max_length: fn(LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>) -> i32,
}
impl std___cpp2rust_codecvt_char__char____mbstate_t_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std___cpp2rust_codecvt_char__char____mbstate_t_>(
            c"St18__cpp2rust_codecvtIcc11__mbstate_tE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_codecvt_char__char____mbstate_t_>(
                offset_of_field!(std___cpp2rust_codecvt_char__char____mbstate_t_, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_codecvt_char__char____mbstate_t_>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_codecvt_base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_codecvt_char__char____mbstate_t_>(
                offset_of_field!(std___cpp2rust_codecvt_char__char____mbstate_t_, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_codecvt_char__char____mbstate_t_>(
                offset_of_field!(std___cpp2rust_codecvt_char__char____mbstate_t_, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std___cpp2rust_codecvt_char__char____mbstate_t__VTable =
        std___cpp2rust_codecvt_char__char____mbstate_t__VTable {
            __type: TypeInfo::of::<std___cpp2rust_codecvt_char__char____mbstate_t_>(
                c"St18__cpp2rust_codecvtIcc11__mbstate_tE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                None
            },
            do_out: |__this, __a0, __a1, __a2, __a3, __a4, __a5, __a6| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_out(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                    __a5,
                    __a6,
                )
            },
            do_unshift: |__this, __a0, __a1, __a2, __a3| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_unshift(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_in: |__this, __a0, __a1, __a2, __a3, __a4, __a5, __a6| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_in(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                    __a5,
                    __a6,
                )
            },
            do_encoding: |__this| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_encoding(LvalueRef::bind(
                    __this.const_cast(),
                ))
            },
            do_always_noconv: |__this| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_always_noconv(LvalueRef::bind(
                    __this.const_cast(),
                ))
            },
            do_length: |__this, __a0, __a1, __a2, __a3| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_length(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_max_length: |__this| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_max_length(LvalueRef::bind(
                    __this.const_cast(),
                ))
            },
        };
    pub fn do_out_virtual(
        this: LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
        __a0: LvalueRef<__mbstate_t>,
        __a1: Ptr<i8>,
        __a2: Ptr<i8>,
        __a3: LvalueRef<Ptr<i8>>,
        __a4: Ptr<i8>,
        __a5: Ptr<i8>,
        __a6: LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_out;
        __f(this, __a0, __a1, __a2, __a3, __a4, __a5, __a6)
    }
    pub fn do_unshift_virtual(
        this: LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
        __a0: LvalueRef<__mbstate_t>,
        __a1: Ptr<i8>,
        __a2: Ptr<i8>,
        __a3: LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_unshift;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_in_virtual(
        this: LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
        __a0: LvalueRef<__mbstate_t>,
        __a1: Ptr<i8>,
        __a2: Ptr<i8>,
        __a3: LvalueRef<Ptr<i8>>,
        __a4: Ptr<i8>,
        __a5: Ptr<i8>,
        __a6: LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_in;
        __f(this, __a0, __a1, __a2, __a3, __a4, __a5, __a6)
    }
    pub fn do_encoding_virtual(
        this: LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
    ) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_encoding;
        __f(this)
    }
    pub fn do_always_noconv_virtual(
        this: LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
    ) -> bool {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .do_always_noconv;
        __f(this)
    }
    pub fn do_length_virtual(
        this: LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
        __a0: LvalueRef<__mbstate_t>,
        __a1: Ptr<i8>,
        __a2: Ptr<i8>,
        __a3: usize,
    ) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_length;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_max_length_virtual(
        this: LvalueRef<Const<std___cpp2rust_codecvt_char__char____mbstate_t_>>,
    ) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_max_length;
        __f(this)
    }
}
impl std___cpp2rust_codecvt_char__char____mbstate_t_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_codecvt_char__char____mbstate_t_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_codecvt_char__char____mbstate_t_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_codecvt_char__char____mbstate_t_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_codecvt_char__char____mbstate_t_ {
    pub fn constructor_1(this: Ptr<Self>, mut references: usize) {
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        field!(this, __base_1).write(<std_codecvt_base>::default());
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_codecvt_char__char____mbstate_t_::__VTABLE_0,
        ));
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_codecvt_char__char____mbstate_t_::__VTABLE_1,
        ));
    }
    pub fn out(
        this: LvalueRef<Const<Self>>,
        state: LvalueRef<__mbstate_t>,
        mut from: Ptr<i8>,
        mut from_end: Ptr<i8>,
        from_next: LvalueRef<Ptr<i8>>,
        mut to: Ptr<i8>,
        mut to_end: Ptr<i8>,
        to_next: LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result {
        let this = this.const_cast();
        let state = state.as_pointer();
        let from_next = from_next.as_pointer();
        let to_next = to_next.as_pointer();
        return {
            std___cpp2rust_codecvt_char__char____mbstate_t_::do_out_virtual(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((state).clone()),
                from,
                from_end,
                LvalueRef::bind((from_next).clone()),
                to,
                to_end,
                LvalueRef::bind((to_next).clone()),
            )
        };
    }
    pub fn unshift(
        this: LvalueRef<Const<Self>>,
        state: LvalueRef<__mbstate_t>,
        mut to: Ptr<i8>,
        mut to_end: Ptr<i8>,
        to_next: LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result {
        let this = this.const_cast();
        let state = state.as_pointer();
        let to_next = to_next.as_pointer();
        return {
            std___cpp2rust_codecvt_char__char____mbstate_t_::do_unshift_virtual(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((state).clone()),
                to,
                to_end,
                LvalueRef::bind((to_next).clone()),
            )
        };
    }
    pub fn in_(
        this: LvalueRef<Const<Self>>,
        state: LvalueRef<__mbstate_t>,
        mut from: Ptr<i8>,
        mut from_end: Ptr<i8>,
        from_next: LvalueRef<Ptr<i8>>,
        mut to: Ptr<i8>,
        mut to_end: Ptr<i8>,
        to_next: LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result {
        let this = this.const_cast();
        let state = state.as_pointer();
        let from_next = from_next.as_pointer();
        let to_next = to_next.as_pointer();
        return {
            std___cpp2rust_codecvt_char__char____mbstate_t_::do_in_virtual(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((state).clone()),
                from,
                from_end,
                LvalueRef::bind((from_next).clone()),
                to,
                to_end,
                LvalueRef::bind((to_next).clone()),
            )
        };
    }
    pub fn encoding(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return {
            std___cpp2rust_codecvt_char__char____mbstate_t_::do_encoding_virtual(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn always_noconv(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            std___cpp2rust_codecvt_char__char____mbstate_t_::do_always_noconv_virtual(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn length(
        this: LvalueRef<Const<Self>>,
        state: LvalueRef<__mbstate_t>,
        mut from: Ptr<i8>,
        mut end: Ptr<i8>,
        mut max: usize,
    ) -> i32 {
        let this = this.const_cast();
        let state = state.as_pointer();
        return {
            std___cpp2rust_codecvt_char__char____mbstate_t_::do_length_virtual(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((state).clone()),
                from,
                end,
                max,
            )
        };
    }
    pub fn max_length(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return {
            std___cpp2rust_codecvt_char__char____mbstate_t_::do_max_length_virtual(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    fn do_out(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<__mbstate_t>,
        mut from: Ptr<i8>,
        mut _a2: Ptr<i8>,
        from_next: LvalueRef<Ptr<i8>>,
        mut to: Ptr<i8>,
        mut _a5: Ptr<i8>,
        to_next: LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result {
        let this = this.const_cast();
        let _a0 = _a0.as_pointer();
        let from_next = from_next.as_pointer();
        let to_next = to_next.as_pointer();
        from_next.write((from).clone());
        to_next.write((to).clone());
        return std_codecvt_base_result_noconv;
    }
    fn do_unshift(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<__mbstate_t>,
        mut to: Ptr<i8>,
        mut _a2: Ptr<i8>,
        to_next: LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result {
        let this = this.const_cast();
        let _a0 = _a0.as_pointer();
        let to_next = to_next.as_pointer();
        to_next.write((to).clone());
        return std_codecvt_base_result_noconv;
    }
    fn do_in(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<__mbstate_t>,
        mut from: Ptr<i8>,
        mut _a2: Ptr<i8>,
        from_next: LvalueRef<Ptr<i8>>,
        mut to: Ptr<i8>,
        mut _a5: Ptr<i8>,
        to_next: LvalueRef<Ptr<i8>>,
    ) -> std_codecvt_base_result {
        let this = this.const_cast();
        let _a0 = _a0.as_pointer();
        let from_next = from_next.as_pointer();
        let to_next = to_next.as_pointer();
        from_next.write((from).clone());
        to_next.write((to).clone());
        return std_codecvt_base_result_noconv;
    }
    fn do_encoding(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
    fn do_always_noconv(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    fn do_length(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<__mbstate_t>,
        mut from: Ptr<i8>,
        mut end: Ptr<i8>,
        mut max: usize,
    ) -> i32 {
        let this = this.const_cast();
        let _a0 = _a0.as_pointer();
        let mut size: usize = (((end).clone() - (from).clone()) as i64) as usize;
        return if size < max { size } else { max } as i32;
    }
    fn do_max_length(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 1;
    }
}
impl Destructible for std___cpp2rust_codecvt_char__char____mbstate_t_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_codecvt_char__char____mbstate_t_::__VTABLE_0,
        ));
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_codecvt_char__char____mbstate_t_::__VTABLE_1,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_codecvt_char__char____mbstate_t_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_codecvt_char__char____mbstate_t_,
}
impl std_codecvt_char__char____mbstate_t_ {
    const __VTABLE_0: std_locale_facet_VTable =
        std_locale_facet_VTable {
            __type: TypeInfo::of::<std_codecvt_char__char____mbstate_t_>(
                c"St7codecvtIcc11__mbstate_tE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_codecvt_char__char____mbstate_t_>(
                        offset_of_field!(std___cpp2rust_codecvt_char__char____mbstate_t_, __base),
                    )
                    .derived_ptr::<std_codecvt_char__char____mbstate_t_>(offset_of_field!(
                        std_codecvt_char__char____mbstate_t_,
                        __base
                    ));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std_codecvt_char__char____mbstate_t_>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_codecvt_char__char____mbstate_t_>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                if __type == ::std::any::TypeId::of::<std_codecvt_base>() {
                    return Some(Box::new(
                        (__p)
                            .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                            .clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_codecvt_char__char____mbstate_t_>(
                        offset_of_field!(std___cpp2rust_codecvt_char__char____mbstate_t_, __base),
                    )
                    .derived_ptr::<std_codecvt_char__char____mbstate_t_>(offset_of_field!(
                        std_codecvt_char__char____mbstate_t_,
                        __base
                    ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_codecvt_char__char____mbstate_t_>(
                        offset_of_field!(std___cpp2rust_codecvt_char__char____mbstate_t_, __base),
                    )
                    .derived_ptr::<std_codecvt_char__char____mbstate_t_>(offset_of_field!(
                        std_codecvt_char__char____mbstate_t_,
                        __base
                    ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
        };
    const __VTABLE_1: std___cpp2rust_codecvt_char__char____mbstate_t__VTable =
        std___cpp2rust_codecvt_char__char____mbstate_t__VTable {
            __type: TypeInfo::of::<std_codecvt_char__char____mbstate_t_>(
                c"St7codecvtIcc11__mbstate_tE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std_codecvt_char__char____mbstate_t_>(
                    offset_of_field!(std_codecvt_char__char____mbstate_t_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std_codecvt_char__char____mbstate_t_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            do_out: |__this, __a0, __a1, __a2, __a3, __a4, __a5, __a6| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_out(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                    __a5,
                    __a6,
                )
            },
            do_unshift: |__this, __a0, __a1, __a2, __a3| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_unshift(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_in: |__this, __a0, __a1, __a2, __a3, __a4, __a5, __a6| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_in(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                    __a5,
                    __a6,
                )
            },
            do_encoding: |__this| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_encoding(LvalueRef::bind(
                    __this.const_cast(),
                ))
            },
            do_always_noconv: |__this| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_always_noconv(LvalueRef::bind(
                    __this.const_cast(),
                ))
            },
            do_length: |__this, __a0, __a1, __a2, __a3| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_length(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_max_length: |__this| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_max_length(LvalueRef::bind(
                    __this.const_cast(),
                ))
            },
        };
}
impl std_codecvt_char__char____mbstate_t_ {
    fn delete_virtual(__p: Ptr<std_codecvt_char__char____mbstate_t_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_codecvt_char__char____mbstate_t_ {
    fn destroy_virtual(this: LvalueRef<std_codecvt_char__char____mbstate_t_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_codecvt_char__char____mbstate_t_ {
    pub fn constructor_1(this: Ptr<Self>, mut references: usize) {
        std___cpp2rust_codecvt_char__char____mbstate_t_::constructor_1(
            field_ptr!(this, __base),
            references,
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_codecvt_char__char____mbstate_t_::__VTABLE_0));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_codecvt_char__char____mbstate_t_::__VTABLE_1));
    }
    fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Vec<i8>>>, mut references: usize) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_codecvt_char__char____mbstate_t_::constructor_1(
            field_ptr!(this, __base),
            references,
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_codecvt_char__char____mbstate_t_::__VTABLE_0));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_codecvt_char__char____mbstate_t_::__VTABLE_1));
    }
}
impl Destructible for std_codecvt_char__char____mbstate_t_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_codecvt_char__char____mbstate_t_::__VTABLE_0));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_codecvt_char__char____mbstate_t_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    pub static id_31: Value<std_locale_id> = Rc::new(RefCell::new({
        let __v: Value<std_locale_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_locale_id::constructor_2(
            __v.as_pointer(),
            std_locale___category { value: (1 as i32) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_codecvt_byname_char__char____mbstate_t_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_codecvt_char__char____mbstate_t_,
}
impl std_codecvt_byname_char__char____mbstate_t_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_codecvt_byname_char__char____mbstate_t_>(
            c"St14codecvt_bynameIcc11__mbstate_tE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_codecvt_char__char____mbstate_t_>(offset_of_field!(
                    std___cpp2rust_codecvt_char__char____mbstate_t_,
                    __base
                ))
                .derived_ptr::<std_codecvt_char__char____mbstate_t_>(offset_of_field!(
                    std_codecvt_char__char____mbstate_t_,
                    __base
                ))
                .derived_ptr::<std_codecvt_byname_char__char____mbstate_t_>(offset_of_field!(
                    std_codecvt_byname_char__char____mbstate_t_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_codecvt_byname_char__char____mbstate_t_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_codecvt_char__char____mbstate_t_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_codecvt_char__char____mbstate_t_>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_codecvt_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base_1)
                        })
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_codecvt_char__char____mbstate_t_>(offset_of_field!(
                    std___cpp2rust_codecvt_char__char____mbstate_t_,
                    __base
                ))
                .derived_ptr::<std_codecvt_char__char____mbstate_t_>(offset_of_field!(
                    std_codecvt_char__char____mbstate_t_,
                    __base
                ))
                .derived_ptr::<std_codecvt_byname_char__char____mbstate_t_>(offset_of_field!(
                    std_codecvt_byname_char__char____mbstate_t_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___cpp2rust_codecvt_char__char____mbstate_t_>(offset_of_field!(
                    std___cpp2rust_codecvt_char__char____mbstate_t_,
                    __base
                ))
                .derived_ptr::<std_codecvt_char__char____mbstate_t_>(offset_of_field!(
                    std_codecvt_char__char____mbstate_t_,
                    __base
                ))
                .derived_ptr::<std_codecvt_byname_char__char____mbstate_t_>(offset_of_field!(
                    std_codecvt_byname_char__char____mbstate_t_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std___cpp2rust_codecvt_char__char____mbstate_t__VTable =
        std___cpp2rust_codecvt_char__char____mbstate_t__VTable {
            __type: TypeInfo::of::<std_codecvt_byname_char__char____mbstate_t_>(
                c"St14codecvt_bynameIcc11__mbstate_tE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std_codecvt_char__char____mbstate_t_>(offset_of_field!(
                        std_codecvt_char__char____mbstate_t_,
                        __base
                    ))
                    .derived_ptr::<std_codecvt_byname_char__char____mbstate_t_>(offset_of_field!(
                        std_codecvt_byname_char__char____mbstate_t_,
                        __base
                    ));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std_codecvt_byname_char__char____mbstate_t_>()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std_codecvt_char__char____mbstate_t_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            do_out: |__this, __a0, __a1, __a2, __a3, __a4, __a5, __a6| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_out(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                    __a5,
                    __a6,
                )
            },
            do_unshift: |__this, __a0, __a1, __a2, __a3| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_unshift(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_in: |__this, __a0, __a1, __a2, __a3, __a4, __a5, __a6| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_in(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                    __a5,
                    __a6,
                )
            },
            do_encoding: |__this| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_encoding(LvalueRef::bind(
                    __this.const_cast(),
                ))
            },
            do_always_noconv: |__this| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_always_noconv(LvalueRef::bind(
                    __this.const_cast(),
                ))
            },
            do_length: |__this, __a0, __a1, __a2, __a3| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_length(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_max_length: |__this| {
                std___cpp2rust_codecvt_char__char____mbstate_t_::do_max_length(LvalueRef::bind(
                    __this.const_cast(),
                ))
            },
        };
}
impl std_codecvt_byname_char__char____mbstate_t_ {
    fn delete_virtual(__p: Ptr<std_codecvt_byname_char__char____mbstate_t_>) {
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_codecvt_byname_char__char____mbstate_t_ {
    fn destroy_virtual(this: LvalueRef<std_codecvt_byname_char__char____mbstate_t_>) {
        let __p = this.as_pointer();
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_codecvt_byname_char__char____mbstate_t_ {
    pub fn constructor_2(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>, mut references: usize) {
        let name = name.const_cast();
        std_codecvt_char__char____mbstate_t_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind((name).clone()),
            references,
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr).write(VPtr::new(
            &std_codecvt_byname_char__char____mbstate_t_::__VTABLE_0,
        ));
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(
            &std_codecvt_byname_char__char____mbstate_t_::__VTABLE_1,
        ));
    }
}
impl Destructible for std_codecvt_byname_char__char____mbstate_t_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(field!(this, __base), __base), __base), __vptr).write(VPtr::new(
            &std_codecvt_byname_char__char____mbstate_t_::__VTABLE_0,
        ));
        field!(field!(field!(this, __base), __base), __vptr).write(VPtr::new(
            &std_codecvt_byname_char__char____mbstate_t_::__VTABLE_1,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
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
        return this == (other);
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this != (other);
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return this < (other);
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
        {
            std_error_condition::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ generic_category_39() }).const_cast()),
            )
        };
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, category_).cloned());
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_error_category::message_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                __return.clone(),
                field!(this, value_).read(),
            )
        };
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value_).read() != 0;
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        {
            std_error_condition {
                value_: 0,
                category_: (({ generic_category_39() }).const_cast()),
            }
        }
    }
}
impl std_error_code {
    pub fn constructor_3_1(this: Ptr<Self>, mut e: std_io_errc) {
        this.write({ make_error_code_40(e) });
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
        {
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_41() }).const_cast()),
            )
        };
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, value_).read();
    }
    pub fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, category_).cloned());
    }
    pub fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.const_cast();
        return {
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                field!(this, value_).read(),
            )
        };
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_error_category::message_virtual(
                LvalueRef::bind(field!(this, category_).cloned()),
                __return.clone(),
                field!(this, value_).read(),
            )
        };
        return;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, value_).read() != 0;
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        {
            std_error_code {
                value_: 0,
                category_: (({ system_category_41() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_42(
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
    }) && ({ { std_error_condition::value(LvalueRef::bind((a).clone())) } } == {
        { std_error_condition::value(LvalueRef::bind((b).clone())) }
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
            temporary!(__tmp_26: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_26 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_42(
                    LvalueRef::bind(__tmp_26.as_pointer()),
                    LvalueRef::bind((condition).clone()),
                )
            }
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
        }) && ({ { std_error_code::value(LvalueRef::bind((code).clone())) } } == {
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
            let mut __bytes = (libcc2rs::c_strerror(code)).to_c_bytes();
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
            let mut __bytes = (libcc2rs::c_strerror(code)).to_c_bytes();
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
        let mut known: bool =
            (code >= 0) && (code <= libc::EHWPOISON) && (code != 41) && (code != 58);
        if known {
            return {
                let __v: Value<std_error_condition> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_error_condition::constructor_2(
                    __v.as_pointer(),
                    code,
                    LvalueRef::bind(({ generic_category_39() }).const_cast()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        return {
            let __v: Value<std_error_condition> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_error_condition::constructor_2(
                __v.as_pointer(),
                code,
                LvalueRef::bind(field_ptr!(this, __base)),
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
pub fn generic_category_39() -> LvalueRef<Const<std_error_category>> {
    let _ = category_43.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_43.with(|v| v.as_pointer()), __base));
}
pub fn system_category_41() -> LvalueRef<Const<std_error_category>> {
    let _ = category_44.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_44.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_27, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_27.as_pointer(),
                    )
                })),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, code: std_error_code, what: LvalueRef<Const<Vec<i8>>>) {
        let what = what.const_cast();
        let code: Value<std_error_code> = Rc::new(RefCell::new(code));
        {
            temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_28 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_29, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_29.as_pointer(),
                                )
                            })
                            .upgrade()
                            .deref())
                            .chars(),
                        );
                        __s
                    }))
                )),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_30 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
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
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: Ptr<i8>,
    ) {
        let category = category.const_cast();
        {
            temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_31 = Rc::new(RefCell::new({
                        let mut __bytes = (what).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_8(this: Ptr<Self>, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.const_cast();
        std_runtime_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write(field!(_a0, code_).cloned());
    }
    pub fn constructor_9(this: Ptr<Self>, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_pointer();
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
thread_local!(
    static category_43: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_43.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static category_44: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_44.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub type std__Ios_Fmtflags = i32;
pub const std__Ios_Fmtflags__S_boolalpha: std__Ios_Fmtflags = 1;
pub const std__Ios_Fmtflags__S_dec: std__Ios_Fmtflags = 2;
pub const std__Ios_Fmtflags__S_fixed: std__Ios_Fmtflags = 4;
pub const std__Ios_Fmtflags__S_hex: std__Ios_Fmtflags = 8;
pub const std__Ios_Fmtflags__S_internal: std__Ios_Fmtflags = 16;
pub const std__Ios_Fmtflags__S_left: std__Ios_Fmtflags = 32;
pub const std__Ios_Fmtflags__S_oct: std__Ios_Fmtflags = 64;
pub const std__Ios_Fmtflags__S_right: std__Ios_Fmtflags = 128;
pub const std__Ios_Fmtflags__S_scientific: std__Ios_Fmtflags = 256;
pub const std__Ios_Fmtflags__S_showbase: std__Ios_Fmtflags = 512;
pub const std__Ios_Fmtflags__S_showpoint: std__Ios_Fmtflags = 1024;
pub const std__Ios_Fmtflags__S_showpos: std__Ios_Fmtflags = 2048;
pub const std__Ios_Fmtflags__S_skipws: std__Ios_Fmtflags = 4096;
pub const std__Ios_Fmtflags__S_unitbuf: std__Ios_Fmtflags = 8192;
pub const std__Ios_Fmtflags__S_uppercase: std__Ios_Fmtflags = 16384;
pub fn operator_bitand_45(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitor_46(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitnot_47(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitor_assign_48(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_46(a.read(), b) } }, (a).clone()) {
            (__tmp_33, __tmp_32) => {
                __tmp_32.write(__tmp_33);
                __tmp_32
            }
        },
    );
}
pub fn operator_bitand_assign_49(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitand_45(a.read(), b) } }, (a).clone()) {
            (__tmp_35, __tmp_34) => {
                __tmp_34.write(__tmp_35);
                __tmp_34
            }
        },
    );
}
pub type std__Ios_Openmode = i32;
pub const std__Ios_Openmode__S_app: std__Ios_Openmode = 1;
pub const std__Ios_Openmode__S_ate: std__Ios_Openmode = 2;
pub const std__Ios_Openmode__S_bin: std__Ios_Openmode = 4;
pub const std__Ios_Openmode__S_in: std__Ios_Openmode = 8;
pub const std__Ios_Openmode__S_out: std__Ios_Openmode = 16;
pub const std__Ios_Openmode__S_trunc: std__Ios_Openmode = 32;
pub const std__Ios_Openmode__S_noreplace: std__Ios_Openmode = 64;
pub fn operator_bitand_50(mut a: std__Ios_Openmode, mut b: std__Ios_Openmode) -> std__Ios_Openmode {
    return ((a as i32) & (b as i32)) as std__Ios_Openmode;
}
pub fn operator_bitor_51(mut a: std__Ios_Openmode, mut b: std__Ios_Openmode) -> std__Ios_Openmode {
    return ((a as i32) | (b as i32)) as std__Ios_Openmode;
}
pub fn operator_bitnot_52(mut a: std__Ios_Openmode) -> std__Ios_Openmode {
    return (!(a as i32)) as std__Ios_Openmode;
}
pub fn operator_bitor_assign_53(
    a: LvalueRef<std__Ios_Openmode>,
    mut b: std__Ios_Openmode,
) -> LvalueRef<Const<std__Ios_Openmode>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_51(a.read(), b) } }, (a).clone()) {
            (__tmp_37, __tmp_36) => {
                __tmp_36.write(__tmp_37);
                __tmp_36
            }
        },
    );
}
pub type std__Ios_Iostate = i32;
pub const std__Ios_Iostate__S_goodbit: std__Ios_Iostate = 0;
pub const std__Ios_Iostate__S_badbit: std__Ios_Iostate = 1;
pub const std__Ios_Iostate__S_eofbit: std__Ios_Iostate = 2;
pub const std__Ios_Iostate__S_failbit: std__Ios_Iostate = 4;
pub fn operator_bitand_54(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub fn operator_bitor_55(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub fn operator_bitnot_56(mut a: std__Ios_Iostate) -> std__Ios_Iostate {
    return (!(a as i32)) as std__Ios_Iostate;
}
pub fn operator_bitor_assign_57(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_55(a.read(), b) } }, (a).clone()) {
            (__tmp_39, __tmp_38) => {
                __tmp_38.write(__tmp_39);
                __tmp_38
            }
        },
    );
}
pub type std__Ios_Seekdir = i32;
pub const std__Ios_Seekdir__S_beg: std__Ios_Seekdir = 0;
pub const std__Ios_Seekdir__S_cur: std__Ios_Seekdir = 1;
pub const std__Ios_Seekdir__S_end: std__Ios_Seekdir = 2;
pub type std_io_errc = i32;
pub const std_io_errc_stream: std_io_errc = 1;
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_iostream_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_iostream_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_iostream_category>(
            c"St28__cpp2rust_iostream_category",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_iostream_category>(offset_of_field!(
                std___cpp2rust_iostream_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_iostream_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_iostream_category>(offset_of_field!(
                std___cpp2rust_iostream_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_iostream_category>(offset_of_field!(
                std___cpp2rust_iostream_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_iostream_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_iostream_category>(
                    offset_of_field!(std___cpp2rust_iostream_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_iostream_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_iostream_category>(
                        offset_of_field!(std___cpp2rust_iostream_category, __base),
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
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_iostream_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_iostream_category>>,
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
impl std___cpp2rust_iostream_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_iostream_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_iostream_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"iostream");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (if code == (std_io_errc_stream as i32) {
                Ptr::<i8>::from_string_literal(b"iostream error")
            } else {
                Ptr::<i8>::from_string_literal(b"Unknown error")
            })
            .to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_iostream_category::__VTABLE_0));
    }
}
pub fn iostream_category_58() -> LvalueRef<Const<std_error_category>> {
    let _ = category_59.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_59.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_40(mut code: std_io_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            code as i32,
            LvalueRef::bind(({ iostream_category_58() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct std___cpp2rust_stream_word {
    #[offset(0)]
    pub index: i32,
    #[offset(8)]
    pub number: i64,
    #[offset(16)]
    #[byte_size(8)]
    pub pointer: AnyPtr,
    #[offset(24)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_stream_word>,
}
thread_local!(
    pub static boolalpha_60: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_boolalpha));
);
thread_local!(
    pub static dec_61: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_dec));
);
thread_local!(
    pub static fixed_62: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_fixed));
);
thread_local!(
    pub static hex_63: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_hex));
);
thread_local!(
    pub static internal_64: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_internal));
);
thread_local!(
    pub static left_65: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_left));
);
thread_local!(
    pub static oct_66: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_oct));
);
thread_local!(
    pub static right_67: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_right));
);
thread_local!(
    pub static scientific_68: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_scientific));
);
thread_local!(
    pub static showbase_69: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showbase));
);
thread_local!(
    pub static showpoint_70: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpoint));
);
thread_local!(
    pub static showpos_71: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpos));
);
thread_local!(
    pub static skipws_72: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_skipws));
);
thread_local!(
    pub static unitbuf_73: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_unitbuf));
);
thread_local!(
    pub static uppercase_74: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_uppercase));
);
thread_local!(
    pub static adjustfield_75: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_46(
            { operator_bitor_46(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right) },
            std__Ios_Fmtflags__S_internal,
        )
    }));
);
thread_local!(
    pub static basefield_76: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_46(
            { operator_bitor_46(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct) },
            std__Ios_Fmtflags__S_hex,
        )
    }));
);
thread_local!(
    pub static floatfield_77: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_46(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    }));
);
thread_local!(
    pub static badbit_78: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_badbit));
);
thread_local!(
    pub static eofbit_79: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_eofbit));
);
thread_local!(
    pub static failbit_80: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_failbit));
);
thread_local!(
    pub static goodbit_81: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_goodbit));
);
thread_local!(
    pub static app_82: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_app));
);
thread_local!(
    pub static ate_83: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_ate));
);
thread_local!(
    pub static binary_84: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_bin));
);
thread_local!(
    pub static in_85: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_in));
);
thread_local!(
    pub static out_86: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_out));
);
thread_local!(
    pub static trunc_87: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_trunc));
);
thread_local!(
    pub static __noreplace_88: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_noreplace));
);
thread_local!(
    pub static beg_89: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_beg));
);
thread_local!(
    pub static cur_90: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_cur));
);
thread_local!(
    pub static end_91: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_end));
);
pub type std_ios_base_event = u32;
pub const std_ios_base_event_erase_event: std_ios_base_event = 0;
pub const std_ios_base_event_imbue_event: std_ios_base_event = 1;
pub const std_ios_base_event_copyfmt_event: std_ios_base_event = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_ios_base_failure {
    #[offset(0)]
    #[byte_size(56)]
    pub __base: std_system_error,
}
impl std_ios_base_failure {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_ios_base_failure>(c"NSt8ios_base7failureE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(
                    std_ios_base_failure,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ios_base_failure>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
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
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(
                    std_ios_base_failure,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(
                    std_ios_base_failure,
                    __base
                ));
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
impl std_ios_base_failure {
    fn delete_virtual(__p: Ptr<std_ios_base_failure>) {
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ios_base_failure {
    fn destroy_virtual(this: LvalueRef<std_ios_base_failure>) {
        let __p = this.as_pointer();
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ios_base_failure {
    pub fn constructor_1(
        this: Ptr<Self>,
        message: LvalueRef<Const<Vec<i8>>>,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let message = message.const_cast();
        let code = code.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            code.read(),
            LvalueRef::bind((message).clone()),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut message: Ptr<i8>,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let code = code.const_cast();
        std_system_error::constructor_3(field_ptr!(this, __base), code.read(), (message).clone());
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_ios_base_failure>>) {
        let _a0 = _a0.const_cast();
        std_system_error::constructor_8(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ios_base_failure>) {
        let _a0 = _a0.as_pointer();
        std_system_error::constructor_9(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct std_ios_base_Init {}
impl std_ios_base_Init {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for std_ios_base_Init {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
impl Default for std_ios_base_Init {
    fn default() -> Self {
        { std_ios_base_Init {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct std_ios_base___callback {
    #[offset(0)]
    #[byte_size(8)]
    pub function: FnPtr<fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
    #[offset(8)]
    pub index: i32,
    #[offset(16)]
    #[byte_size(8)]
    pub next: Ptr<std_ios_base___callback>,
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(64)]
pub struct std_ios_base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_ios_base_VTable>,
    #[offset(8)]
    flags_: std__Ios_Fmtflags,
    #[offset(16)]
    precision_: isize,
    #[offset(24)]
    width_: isize,
    #[offset(32)]
    state_: std__Ios_Iostate,
    #[offset(36)]
    exceptions_: std__Ios_Iostate,
    #[offset(40)]
    #[byte_size(8)]
    callbacks_: Ptr<std_ios_base___callback>,
    #[offset(48)]
    #[byte_size(8)]
    words_: Ptr<std___cpp2rust_stream_word>,
    #[offset(56)]
    #[byte_size(8)]
    locale_: std_locale,
}
pub struct std_ios_base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_ios_base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_ios_base>),
    pub __destroy: fn(Ptr<std_ios_base>),
}
impl std_ios_base {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_ios_base>(c"St8ios_base"),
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
    };
}
impl std_ios_base {
    fn delete_virtual(__p: Ptr<std_ios_base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ios_base {
    fn destroy_virtual(this: LvalueRef<std_ios_base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ios_base {
    pub fn flags_4(this: LvalueRef<Const<Self>>) -> std__Ios_Fmtflags {
        let this = this.const_cast();
        return field!(this, flags_).read();
    }
    pub fn flags_5(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = field!(this, flags_).read();
        field!(this, flags_).write(flags);
        return old;
    }
    pub fn setf_6(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = field!(this, flags_).read();
        operator_bitor_assign_48(LvalueRef::bind(field_ptr!(this, flags_)), flags);
        return old;
    }
    pub fn setf_7(
        this: LvalueRef<Self>,
        mut flags: std__Ios_Fmtflags,
        mut mask: std__Ios_Fmtflags,
    ) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = field!(this, flags_).read();
        let __rhs = {
            operator_bitor_46(
                { operator_bitand_45(field!(this, flags_).read(), { operator_bitnot_47(mask) }) },
                { operator_bitand_45(flags, mask) },
            )
        };
        field!(this, flags_).write(__rhs);
        return old;
    }
    pub fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_pointer();
        operator_bitand_assign_49(LvalueRef::bind(field_ptr!(this, flags_)), {
            operator_bitnot_47(mask)
        });
    }
    pub fn precision_9(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.const_cast();
        return field!(this, precision_).read();
    }
    pub fn precision_10(this: LvalueRef<Self>, mut precision: isize) -> isize {
        let this = this.as_pointer();
        let mut old: isize = field!(this, precision_).read();
        field!(this, precision_).write(precision);
        return old;
    }
    pub fn width_11(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.const_cast();
        return field!(this, width_).read();
    }
    pub fn width_12(this: LvalueRef<Self>, mut width: isize) -> isize {
        let this = this.as_pointer();
        let mut old: isize = field!(this, width_).read();
        field!(this, width_).write(width);
        return old;
    }
    pub fn sync_with_stdio(mut sync: bool) -> bool {
        let mut old: bool = synced_92.with(|rc| *rc.borrow());
        synced_92.with(|rc| *rc.borrow_mut() = sync);
        return old;
    }
    pub fn imbue(
        this: LvalueRef<Self>,
        __return: Ptr<std_locale>,
        loc: LvalueRef<Const<std_locale>>,
    ) {
        let this = this.as_pointer();
        let loc = loc.const_cast();
        let old: Ptr<std_locale> = __return.clone();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, locale_)));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind((loc).clone()),
        );
        {
            std_ios_base::__notify(
                LvalueRef::bind(this.clone()),
                std_ios_base_event_imbue_event,
            )
        };
        _returned_old.release();
        return;
    }
    pub fn getloc(this: LvalueRef<Const<Self>>, __return: Ptr<std_locale>) {
        let this = this.const_cast();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, locale_)));
        return;
    }
    pub fn _M_getloc(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_locale>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, locale_));
    }
    pub fn xalloc() -> i32 {
        return (*next_93.with(Value::clone).borrow_mut()).postfix_inc();
    }
    pub fn iword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<i64> {
        let this = this.as_pointer();
        let word: Ptr<std___cpp2rust_stream_word> =
            ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index) }).as_pointer();
        {
            std_ios_base::__check_word(LvalueRef::bind(this.clone()), index)
        };
        return LvalueRef::bind(field_ptr!(word, number));
    }
    pub fn pword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<AnyPtr> {
        let this = this.as_pointer();
        let word: Ptr<std___cpp2rust_stream_word> =
            ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index) }).as_pointer();
        {
            std_ios_base::__check_word(LvalueRef::bind(this.clone()), index)
        };
        return LvalueRef::bind(field_ptr!(word, pointer));
    }
    pub fn register_callback(
        this: LvalueRef<Self>,
        mut function: FnPtr<fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
        mut index: i32,
    ) {
        let this = this.as_pointer();
        field!(this, callbacks_).write(Ptr::alloc(std_ios_base___callback {
            function: (function).clone(),
            index: index,
            next: field!(this, callbacks_).cloned(),
        }));
    }
    fn constructor_2(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        field!(this, flags_)
            .write({ operator_bitor_46(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) });
        field!(this, precision_).write(6_isize);
        field!(this, width_).write(0_isize);
        field!(this, state_).write(0 as std__Ios_Iostate);
        field!(this, exceptions_).write(0 as std__Ios_Iostate);
        field!(this, callbacks_).write(Ptr::<std_ios_base___callback>::null());
        field!(this, words_).write(Ptr::<std___cpp2rust_stream_word>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
    }
    fn __notify(this: LvalueRef<Self>, mut event: std_ios_base_event) {
        let this = this.as_pointer();
        {
            let mut it: Ptr<std_ios_base___callback> = field!(this, callbacks_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    {
                        field!(it, function).cloned().call(
                            event,
                            LvalueRef::bind((this).clone()),
                            field!(it, index).read(),
                        )
                    };
                }
                it = field!(it, next).cloned();
            }
        }
    }
    fn __forget(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while !((field!(this, callbacks_).cloned()).is_null()) {
            let mut next: Ptr<std_ios_base___callback> =
                field!(field!(this, callbacks_).cloned(), next).cloned();
            field!(this, callbacks_).cloned().delete();
            field!(this, callbacks_).write((next).clone());
        }
        'loop_: while !((field!(this, words_).cloned()).is_null()) {
            let mut next: Ptr<std___cpp2rust_stream_word> =
                field!(field!(this, words_).cloned(), next).cloned();
            field!(this, words_).cloned().delete();
            field!(this, words_).write((next).clone());
        }
    }
    fn __check_word(this: LvalueRef<Self>, mut index: i32) {
        let this = this.as_pointer();
        if (index < 0) || (index == 2147483647) {
            let word: Ptr<std___cpp2rust_stream_word> =
                ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index) }).as_pointer();
            field!(word, number).write(0_i64);
            field!(word, pointer).write(AnyPtr::default());
            operator_bitor_assign_57(
                LvalueRef::bind(field_ptr!(this, state_)),
                1 as std__Ios_Iostate,
            );
            if ({ operator_bitand_54(field!(this, exceptions_).read(), 1 as std__Ios_Iostate) })
                != 0
            {
                {
                    temporary!(__tmp_40: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_ios_base_failure as ZeroInitialization>::zero_init(),
                            );
                            std_ios_base_failure::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(b"ios_base::iword"),
                                LvalueRef::bind(temporary!(
                                    __tmp_40,
                                    std_error_code::constructor_3_1(
                                        __tmp_40.as_pointer(),
                                        std_io_errc_stream
                                    )
                                )),
                            );
                            __p
                        },
                        "failure",
                        [
                            ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }))
                            }),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                                }))
                            }),
                        ],
                    )
                };
            }
        }
    }
    fn __word(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<std___cpp2rust_stream_word> {
        let this = this.as_pointer();
        {
            let mut it: Ptr<std___cpp2rust_stream_word> = field!(this, words_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    if { field!(it, index).read() } == { index } {
                        return LvalueRef::bind(it);
                    }
                }
                it = field!(it, next).cloned();
            }
        }
        field!(this, words_).write(Ptr::alloc(std___cpp2rust_stream_word {
            index: index,
            number: 0_i64,
            pointer: AnyPtr::default(),
            next: field!(this, words_).cloned(),
        }));
        return LvalueRef::bind(field!(this, words_).cloned());
    }
    fn __copy_format(this: LvalueRef<Self>, other: LvalueRef<Const<std_ios_base>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            std_ios_base::__forget(LvalueRef::bind(this.clone()))
        };
        let mut last: Ptr<Ptr<std_ios_base___callback>> = field_ptr!(this, callbacks_);
        {
            let mut it: Ptr<std_ios_base___callback> = field!(other, callbacks_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    last.write(Ptr::alloc(std_ios_base___callback {
                        function: field!(it, function).cloned(),
                        index: field!(it, index).read(),
                        next: Ptr::<std_ios_base___callback>::null(),
                    }));
                    last = field_ptr!(last.read(), next);
                }
                it = field!(it, next).cloned();
            }
        }
        {
            let mut it: Ptr<std___cpp2rust_stream_word> = field!(other, words_).cloned();
            'loop_: while !((it).is_null()) {
                'for_body: {
                    let word: Ptr<std___cpp2rust_stream_word> = ({
                        std_ios_base::__word(
                            LvalueRef::bind(this.clone()),
                            field!(it, index).read(),
                        )
                    })
                    .as_pointer();
                    field!(word, number).write(field!(it, number).read());
                    field!(word, pointer).write(field!(it, pointer).cloned());
                }
                it = field!(it, next).cloned();
            }
        }
        field!(this, flags_).write(field!(other, flags_).read());
        field!(this, precision_).write(field!(other, precision_).read());
        field!(this, width_).write(field!(other, width_).read());
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
    }
    fn __swap_format(this: LvalueRef<Self>, other: LvalueRef<std_ios_base>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, flags_)).bind_lvalue(),
            (field_ptr!(other, flags_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, precision_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, precision_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, width_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, width_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, state_)).bind_lvalue(),
            (field_ptr!(other, state_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, exceptions_)).bind_lvalue(),
            (field_ptr!(other, exceptions_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, callbacks_)).bind_lvalue(),
            (field_ptr!(other, callbacks_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, words_)).bind_lvalue(),
            (field_ptr!(other, words_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, locale_)).bind_lvalue(),
            (field_ptr!(other, locale_)).bind_lvalue(),
        );
    }
}
impl Destructible for std_ios_base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        {
            std_ios_base::__notify(
                LvalueRef::bind(this.clone()),
                std_ios_base_event_erase_event,
            )
        };
        {
            std_ios_base::__forget(LvalueRef::bind(this.clone()))
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn dec_94(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_pointer();
    {
        std_ios_base::setf_7(
            LvalueRef::bind((stream).clone()),
            2 as std__Ios_Fmtflags,
            74 as std__Ios_Fmtflags,
        )
    };
    return LvalueRef::bind((stream).clone());
}
pub fn hex_95(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_pointer();
    {
        std_ios_base::setf_7(
            LvalueRef::bind((stream).clone()),
            8 as std__Ios_Fmtflags,
            74 as std__Ios_Fmtflags,
        )
    };
    return LvalueRef::bind((stream).clone());
}
thread_local!(
    static category_59: Value<std___cpp2rust_iostream_category> = {
        let __static: Value<std___cpp2rust_iostream_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_iostream_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_iostream_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_59.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static synced_92: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    static next_93: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits, CppRecord, MoveAssignable)]
#[byte_size(64)]
pub struct std_basic_streambuf_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_basic_streambuf_char__std_char_traits_char___VTable>,
    #[offset(8)]
    #[byte_size(8)]
    eback_: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    gptr_: Ptr<i8>,
    #[offset(24)]
    #[byte_size(8)]
    egptr_: Ptr<i8>,
    #[offset(32)]
    #[byte_size(8)]
    pbase_: Ptr<i8>,
    #[offset(40)]
    #[byte_size(8)]
    pptr_: Ptr<i8>,
    #[offset(48)]
    #[byte_size(8)]
    epptr_: Ptr<i8>,
    #[offset(56)]
    #[byte_size(8)]
    locale_: std_locale,
}
pub struct std_basic_streambuf_char__std_char_traits_char___VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std_basic_streambuf_char__std_char_traits_char__>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std_basic_streambuf_char__std_char_traits_char__>),
    pub __destroy: fn(Ptr<std_basic_streambuf_char__std_char_traits_char__>),
    pub imbue: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        LvalueRef<Const<std_locale>>,
    ),
    pub setbuf: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        Ptr<i8>,
        isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    pub seekoff: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub showmanyc: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> isize,
    pub xsgetn:
        fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, Ptr<i8>, isize) -> isize,
    pub underflow: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub uflow: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub pbackfail: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
    pub xsputn:
        fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, Ptr<i8>, isize) -> isize,
    pub overflow: fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std_basic_streambuf_char__std_char_traits_char__>(
                c"St15basic_streambufIcSt11char_traitsIcEE",
            ),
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
            imbue: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            showmanyc: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            xsgetn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::underflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            uflow: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            pbackfail: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::pbackfail(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::overflow(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
        };
    pub fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().imbue;
        __f(this, __a0)
    }
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().setbuf;
        __f(this, __a0, __a1)
    }
    pub fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().seekpos;
        __f(this, __a0, __a1)
    }
    pub fn sync_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().sync;
        __f(this)
    }
    pub fn showmanyc_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().showmanyc;
        __f(this)
    }
    pub fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsgetn;
        __f(this, __a0, __a1)
    }
    pub fn underflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().underflow;
        __f(this)
    }
    pub fn uflow_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().uflow;
        __f(this)
    }
    pub fn pbackfail_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().pbackfail;
        __f(this, __a0)
    }
    pub fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().xsputn;
        __f(this, __a0, __a1)
    }
    pub fn overflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_streambuf_char__std_char_traits_char__>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    pub fn getloc(this: LvalueRef<Const<Self>>, __return: Ptr<std_locale>) {
        let this = this.const_cast();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, locale_)));
        return;
    }
    pub fn pubseekpos(
        this: LvalueRef<Self>,
        mut position: std_fpos___mbstate_t_,
        mut mode: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_char__std_char_traits_char__::seekpos_virtual(
                LvalueRef::bind(this.clone()),
                position,
                mode,
            )
        };
    }
    pub fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn in_avail(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        let mut n: isize =
            (field!(this, egptr_).cloned() - field!(this, gptr_).cloned()) as i64 as isize;
        return if n != 0_isize {
            n
        } else {
            {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc_virtual(
                    LvalueRef::bind(this.clone()),
                )
            }
        };
    }
    pub fn snextc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if {
            temporary!(__tmp_41: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_41 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                temporary!(__tmp_42 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32)));
                char_traits_eq_int_type_97(
                    LvalueRef::bind(__tmp_41.as_pointer()),
                    LvalueRef::bind(__tmp_42.as_pointer()),
                )
            }
        } {
            ({ char_traits_eof_96() }) as i32
        } else {
            {
                std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                    this.clone(),
                ))
            }
        };
    }
    pub fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            let mut c: i32 =
                ({ char_traits_to_int_type_98(LvalueRef::bind(field!(this, gptr_).cloned())) })
                    as i32;
            field!(this, gptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return c;
        }
        return {
            std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn sgetc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if { field!(this, gptr_).cloned() } != { field!(this, egptr_).cloned() } {
            ({ char_traits_to_int_type_98(LvalueRef::bind(field!(this, gptr_).cloned())) }) as i32
        } else {
            {
                std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                    LvalueRef::bind(this.clone()),
                )
            }
        };
    }
    pub fn sgetn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_char__std_char_traits_char__::xsgetn_virtual(
                LvalueRef::bind(this.clone()),
                chars,
                n,
            )
        };
    }
    pub fn sungetc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if { field!(this, gptr_).cloned() } == { field!(this, eback_).cloned() } {
            return {
                std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
                    LvalueRef::bind(this.clone()),
                    -1 as i32,
                )
            };
        }
        field!(this, gptr_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return ({ char_traits_to_int_type_98(LvalueRef::bind(field!(this, gptr_).cloned())) })
            as i32;
    }
    pub fn sputc(this: LvalueRef<Self>, c: i8) -> i32 {
        let this = this.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        if { field!(this, pptr_).cloned() } != { field!(this, epptr_).cloned() } {
            field!(this, pptr_).cloned().write({ *c.borrow() });
            field!(this, pptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return ({ char_traits_to_int_type_98(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        return {
            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                LvalueRef::bind(this.clone()),
                ({ char_traits_to_int_type_98(LvalueRef::bind(c.as_pointer())) }) as i32,
            )
        };
    }
    pub fn sputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
                LvalueRef::bind(this.clone()),
                chars,
                n,
            )
        };
    }
    fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, eback_).write(Ptr::<i8>::null());
        field!(this, gptr_).write(Ptr::<i8>::null());
        field!(this, egptr_).write(Ptr::<i8>::null());
        field!(this, pbase_).write(Ptr::<i8>::null());
        field!(this, pptr_).write(Ptr::<i8>::null());
        field!(this, epptr_).write(Ptr::<i8>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
    }
    fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) {
        let other = other.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, eback_).write(field!(other, eback_).cloned());
        field!(this, gptr_).write(field!(other, gptr_).cloned());
        field!(this, egptr_).write(field!(other, egptr_).cloned());
        field!(this, pbase_).write(field!(other, pbase_).cloned());
        field!(this, pptr_).write(field!(other, pptr_).cloned());
        field!(this, epptr_).write(field!(other, epptr_).cloned());
        std_locale::constructor_2(
            field_ptr!(this, locale_),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
    }
    fn eback(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, eback_).cloned();
    }
    fn gptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, gptr_).cloned();
    }
    fn egptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, egptr_).cloned();
    }
    fn gbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_pointer();
        {
            let _ptr = field!(this, gptr_);
            _ptr.write(_ptr.read() + n)
        };
    }
    fn setg(this: LvalueRef<Self>, mut begin: Ptr<i8>, mut next: Ptr<i8>, mut end: Ptr<i8>) {
        let this = this.as_pointer();
        field!(this, eback_).write((begin).clone());
        field!(this, gptr_).write((next).clone());
        field!(this, egptr_).write((end).clone());
    }
    fn pbase(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, pbase_).cloned();
    }
    fn pptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, pptr_).cloned();
    }
    fn epptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, epptr_).cloned();
    }
    fn pbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_pointer();
        {
            let _ptr = field!(this, pptr_);
            _ptr.write(_ptr.read() + n)
        };
    }
    fn setp(this: LvalueRef<Self>, mut begin: Ptr<i8>, mut end: Ptr<i8>) {
        let this = this.as_pointer();
        field!(this, pbase_).write((begin).clone());
        field!(this, pptr_).write((begin).clone());
        field!(this, epptr_).write((end).clone());
    }
    fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: Ptr<i8>,
        mut _a1: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return (this).clone();
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut _a0: i64,
        mut _a1: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn seekpos(
        this: LvalueRef<Self>,
        mut _a0: std_fpos___mbstate_t_,
        mut _a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 0;
    }
    fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        return 0_isize;
    }
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut read: isize = 0_isize;
        'loop_: while read < n {
            let mut available: isize =
                (field!(this, egptr_).cloned() - field!(this, gptr_).cloned()) as i64 as isize;
            if available > 0_isize {
                let mut count: isize = if available < (n - read) {
                    available
                } else {
                    n - read
                };
                {
                    char_traits_copy_99(
                        chars.offset((read) as isize),
                        field!(this, gptr_).cloned(),
                        count as usize,
                    )
                };
                {
                    let _ptr = field!(this, gptr_);
                    _ptr.write(_ptr.read() + count)
                };
                read += count;
                continue 'loop_;
            }
            let c: Value<i32> = Rc::new(RefCell::new({
                std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
                    this.clone(),
                ))
            }));
            if {
                temporary!(__tmp_43: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_43 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32)));
                    char_traits_eq_int_type_97(
                        LvalueRef::bind(c.as_pointer()),
                        LvalueRef::bind(__tmp_43.as_pointer()),
                    )
                }
            } {
                break;
            }
            let __rhs = ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer())) }) as i8;
            elem!(chars, read).write(__rhs);
            read.prefix_inc();
        }
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_96() }) as i32;
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if {
            temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_45: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_44 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                            LvalueRef::bind(this.clone()),
                        )
                    }))
                );
                temporary!(__tmp_45 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32)));
                char_traits_eq_int_type_97(
                    LvalueRef::bind(__tmp_44.as_pointer()),
                    LvalueRef::bind(__tmp_45.as_pointer()),
                )
            }
        } {
            return ({ char_traits_eof_96() }) as i32;
        }
        let mut c: i32 =
            ({ char_traits_to_int_type_98(LvalueRef::bind(field!(this, gptr_).cloned())) }) as i32;
        field!(this, gptr_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return c;
    }
    fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_96() }) as i32;
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut written: isize = 0_isize;
        'loop_: while written < n {
            let mut available: isize =
                (field!(this, epptr_).cloned() - field!(this, pptr_).cloned()) as i64 as isize;
            if available > 0_isize {
                let mut count: isize = if available < (n - written) {
                    available
                } else {
                    n - written
                };
                {
                    char_traits_copy_99(
                        field!(this, pptr_).cloned(),
                        chars.offset((written) as isize),
                        count as usize,
                    )
                };
                {
                    let _ptr = field!(this, pptr_);
                    _ptr.write(_ptr.read() + count)
                };
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_46: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_47: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_46 = Rc::new(RefCell::new({
                            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                LvalueRef::bind(this.clone()),
                                ({
                                    char_traits_to_int_type_98(LvalueRef::bind(
                                        chars.offset((written) as isize),
                                    ))
                                }) as i32,
                            )
                        }))
                    );
                    temporary!(__tmp_47 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32)));
                    char_traits_eq_int_type_97(
                        LvalueRef::bind(__tmp_46.as_pointer()),
                        LvalueRef::bind(__tmp_47.as_pointer()),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    fn overflow(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_96() }) as i32;
    }
}
impl Destructible for std_basic_streambuf_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl CopyAssignable for std_basic_streambuf_char__std_char_traits_char__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) -> LvalueRef<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        field!(this, eback_).write(field!(other, eback_).cloned());
        field!(this, gptr_).write(field!(other, gptr_).cloned());
        field!(this, egptr_).write(field!(other, egptr_).cloned());
        field!(this, pbase_).write(field!(other, pbase_).cloned());
        field!(this, pptr_).write(field!(other, pptr_).cloned());
        field!(this, epptr_).write(field!(other, epptr_).cloned());
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_istreambuf_iterator_char____proxy {
    #[offset(0)]
    value_: i8,
    #[offset(8)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
}
impl std_istreambuf_iterator_char____proxy {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut value: i8,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        field!(this, value_).write(value);
        field!(this, buffer_).write((buffer).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_istreambuf_iterator_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
}
impl std_istreambuf_iterator_char__std_char_traits_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_pointer();
        field!(this, buffer_).write({
            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        });
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return ({
            std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                field!(this, buffer_).cloned(),
            ))
        }) as i8;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        {
            std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                field!(this, buffer_).cloned(),
            ))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_istreambuf_iterator_char____proxy {
        let this = this.as_pointer();
        return {
            let __v: Value<std_istreambuf_iterator_char____proxy> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_istreambuf_iterator_char____proxy::constructor_1(
                __v.as_pointer(),
                ({
                    std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                        field!(this, buffer_).cloned(),
                    ))
                }) as i8,
                field!(this, buffer_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            ({
                std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32
        } == {
            ({
                std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                    (other).clone(),
                ))
            }) as i32
        };
    }
    pub fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((field!(this, buffer_).cloned()).is_null())
            || (({
                std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                    field!(this, buffer_).cloned(),
                ))
            }) == (-1_i32 as i32));
    }
}
impl IteratorTraits for std_istreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = i64;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = i8;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_istreambuf_iterator_char__std_char_traits_char__ {
    fn default() -> Self {
        {
            std_istreambuf_iterator_char__std_char_traits_char__ {
                buffer_: Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null(),
            }
        }
    }
}
pub fn operator_eq_101(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        std_istreambuf_iterator_char__std_char_traits_char__::equal(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
}
pub fn operator_ne_102(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({
        std_istreambuf_iterator_char__std_char_traits_char__::equal(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ostreambuf_iterator_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    #[offset(8)]
    failed_: bool,
}
impl std_ostreambuf_iterator_char__std_char_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_pointer();
        field!(this, buffer_).write({
            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        });
        field!(this, failed_).write((field!(this, buffer_).cloned()).is_null());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        mut value: i8,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if (!(field!(this, failed_).read()))
            && (({
                std_basic_streambuf_char__std_char_traits_char__::sputc(
                    LvalueRef::bind(field!(this, buffer_).cloned()),
                    value,
                )
            }) == (-1_i32 as i32))
        {
            field!(this, failed_).write(true);
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn failed(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, failed_).read();
    }
}
impl IteratorTraits for std_ostreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
thread_local!(
    pub static upper_103: Value<u16> = Rc::new(RefCell::new((1 << 8) as u16));
);
thread_local!(
    pub static lower_104: Value<u16> = Rc::new(RefCell::new((1 << 9) as u16));
);
thread_local!(
    pub static alpha_105: Value<u16> = Rc::new(RefCell::new((1 << 10) as u16));
);
thread_local!(
    pub static digit_106: Value<u16> = Rc::new(RefCell::new((1 << 11) as u16));
);
thread_local!(
    pub static xdigit_107: Value<u16> = Rc::new(RefCell::new((1 << 12) as u16));
);
thread_local!(
    pub static space_108: Value<u16> = Rc::new(RefCell::new((1 << 13) as u16));
);
thread_local!(
    pub static print_109: Value<u16> = Rc::new(RefCell::new((1 << 14) as u16));
);
thread_local!(
    pub static graph_110: Value<u16> =
        Rc::new(RefCell::new((((1 << 10) | (1 << 11)) | (1 << 2)) as u16));
);
thread_local!(
    pub static cntrl_111: Value<u16> = Rc::new(RefCell::new((1 << 1) as u16));
);
thread_local!(
    pub static punct_112: Value<u16> = Rc::new(RefCell::new((1 << 2) as u16));
);
thread_local!(
    pub static alnum_113: Value<u16> = Rc::new(RefCell::new(((1 << 10) | (1 << 11)) as u16));
);
thread_local!(
    pub static blank_114: Value<u16> = Rc::new(RefCell::new(1_u16));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ctype_base {}
impl std_ctype_base {
    pub fn __classic_mask(mut c: i32) -> u16 {
        if (c >= (('a' as i8) as i32)) && (c <= (('z' as i8) as i32)) {
            return (((((512 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if c <= (('f' as i8) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if (c >= (('A' as i8) as i32)) && (c <= (('Z' as i8) as i32)) {
            return (((((256 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if c <= (('F' as i8) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if (c >= (('0' as i8) as i32)) && (c <= (('9' as i8) as i32)) {
            return ((((2048 as u16) as i32) | ((4096 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if c == ((' ' as i8) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if c == (('\t' as i8) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((2 as u16) as i32)) as u16;
        }
        if (c >= (('\n' as i8) as i32)) && (c <= (('\r' as i8) as i32)) {
            return (((8192 as u16) as i32) | ((2 as u16) as i32)) as u16;
        }
        if ((c >= 0) && (c < ((' ' as i8) as i32))) || (c == 127) {
            return 2 as u16;
        }
        return if (c > ((' ' as i8) as i32)) && (c < 127) {
            (((4 as u16) as i32) | ((16384 as u16) as i32)) as u16
        } else {
            0_u16
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(512)]
pub struct std___cpp2rust_ctype_table {
    #[offset(0)]
    #[byte_size(512)]
    #[array_len(256)]
    pub masks: Box<[u16]>,
}
impl std___cpp2rust_ctype_table {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, masks).write((0..256).map(|_| 0_u16).collect::<Box<[u16]>>());
        {
            let mut c: i32 = 0;
            'loop_: while c < 256 {
                'for_body: {
                    let __rhs = { std_ctype_base::__classic_mask(c) };
                    array_elem!(this, masks, c).write(__rhs);
                }
                c.prefix_inc();
            }
        }
    }
    pub fn use_c_library(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut c: i32 = 0;
            'loop_: while c < 256 {
                'for_body: {
                    let mut mask: i32 = 0;
                    mask |= if libcc2rs::ctype::isupper(c) != 0 {
                        (256 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::islower(c) != 0 {
                        (512 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isalpha(c) != 0 {
                        (1024 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isdigit(c) != 0 {
                        (2048 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isxdigit(c) != 0 {
                        (4096 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isspace(c) != 0 {
                        (8192 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isprint(c) != 0 {
                        (16384 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::iscntrl(c) != 0 {
                        (2 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::ispunct(c) != 0 {
                        (4 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isblank(c) != 0 {
                        (1 as u16) as i32
                    } else {
                        0
                    };
                    array_elem!(this, masks, c).write(mask as u16);
                }
                c.prefix_inc();
            }
        }
    }
}
thread_local!(
    pub static table_size_115: Value<usize> = Rc::new(RefCell::new(256_usize));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std_ctype_char_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_locale_facet,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: std_ctype_base,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_ctype_char__VTable>,
    #[offset(16)]
    #[byte_size(8)]
    table_: Ptr<u16>,
    #[offset(24)]
    #[byte_size(8)]
    owned_: Ptr<u16>,
}
pub struct std_ctype_char__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_ctype_char_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub do_toupper_17: fn(LvalueRef<Const<std_ctype_char_>>, i8) -> i8,
    pub do_toupper_18: fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>) -> Ptr<i8>,
    pub do_tolower_19: fn(LvalueRef<Const<std_ctype_char_>>, i8) -> i8,
    pub do_tolower_20: fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>) -> Ptr<i8>,
    pub do_widen_21: fn(LvalueRef<Const<std_ctype_char_>>, i8) -> i8,
    pub do_widen_22: fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>, Ptr<i8>) -> Ptr<i8>,
    pub do_narrow_23: fn(LvalueRef<Const<std_ctype_char_>>, i8, i8) -> i8,
    pub do_narrow_24:
        fn(LvalueRef<Const<std_ctype_char_>>, Ptr<i8>, Ptr<i8>, i8, Ptr<i8>) -> Ptr<i8>,
}
impl std_ctype_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        do_toupper_17: |__this, __a0| {
            std_ctype_char_::do_toupper_17(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_toupper_18: |__this, __a0, __a1| {
            std_ctype_char_::do_toupper_18(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_tolower_19: |__this, __a0| {
            std_ctype_char_::do_tolower_19(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_tolower_20: |__this, __a0, __a1| {
            std_ctype_char_::do_tolower_20(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_widen_21: |__this, __a0| {
            std_ctype_char_::do_widen_21(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_widen_22: |__this, __a0, __a1, __a2| {
            std_ctype_char_::do_widen_22(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_narrow_23: |__this, __a0, __a1| {
            std_ctype_char_::do_narrow_23(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.const_cast()),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub fn do_toupper_17_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_toupper_17;
        __f(this, __a0)
    }
    pub fn do_toupper_18_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_toupper_18;
        __f(this, __a0, __a1)
    }
    pub fn do_tolower_19_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_tolower_19;
        __f(this, __a0)
    }
    pub fn do_tolower_20_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_tolower_20;
        __f(this, __a0, __a1)
    }
    pub fn do_widen_21_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_widen_21;
        __f(this, __a0)
    }
    pub fn do_widen_22_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
        __a2: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_widen_22;
        __f(this, __a0, __a1, __a2)
    }
    pub fn do_narrow_23_virtual(this: LvalueRef<Const<std_ctype_char_>>, __a0: i8, __a1: i8) -> i8 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_narrow_23;
        __f(this, __a0, __a1)
    }
    pub fn do_narrow_24_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: Ptr<i8>,
        __a1: Ptr<i8>,
        __a2: i8,
        __a3: Ptr<i8>,
    ) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_narrow_24;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_ctype_char_ {
    fn delete_virtual(__p: Ptr<std_ctype_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ctype_char_ {
    fn destroy_virtual(this: LvalueRef<std_ctype_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ctype_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut table: Ptr<u16>,
        mut del: bool,
        mut references: usize,
    ) {
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        field!(this, __base_1).write(<std_ctype_base>::default());
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        field!(this, table_).write(if !((table).is_null()) {
            (table).clone()
        } else {
            { std_ctype_char_::classic_table() }
        });
        field!(this, owned_).write(if (!((table).is_null())) && (del) {
            (table).clone()
        } else {
            Ptr::<u16>::null()
        });
    }
    pub fn is_2(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: i8) -> bool {
        let this = this.const_cast();
        return ({ (elem!(field!(this, table_).cloned(), c as u8).read()) as i32 } & {
            kinds as i32
        }) != 0;
    }
    pub fn is_3(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut kinds: Ptr<u16>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                kinds.write(elem!(field!(this, table_).cloned(), (begin.read()) as u8).read());
                kinds.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    pub fn scan_is(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while ({ (begin).clone() } != { (end).clone() })
            && (!({ std_ctype_char_::is_2(LvalueRef::bind(this.clone()), kinds, begin.read()) }))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub fn scan_not(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while ({ (begin).clone() } != { (end).clone() })
            && ({ std_ctype_char_::is_2(LvalueRef::bind(this.clone()), kinds, begin.read()) })
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub fn toupper_6(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_toupper_17_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn toupper_7(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_toupper_18_virtual(LvalueRef::bind(this.clone()), begin, end)
        };
    }
    pub fn tolower_8(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_tolower_19_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn tolower_9(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_tolower_20_virtual(LvalueRef::bind(this.clone()), begin, end)
        };
    }
    pub fn widen_10(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_widen_21_virtual(LvalueRef::bind(this.clone()), c) };
    }
    pub fn widen_11(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_widen_22_virtual(LvalueRef::bind(this.clone()), begin, end, to)
        };
    }
    pub fn narrow_12(this: LvalueRef<Const<Self>>, mut c: i8, mut other: i8) -> i8 {
        let this = this.const_cast();
        return { std_ctype_char_::do_narrow_23_virtual(LvalueRef::bind(this.clone()), c, other) };
    }
    pub fn narrow_13(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut other: i8,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ctype_char_::do_narrow_24_virtual(
                LvalueRef::bind(this.clone()),
                begin,
                end,
                other,
                to,
            )
        };
    }
    pub fn table(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return field!(this, table_).cloned();
    }
    pub fn classic_table() -> Ptr<u16> {
        let _ = table_116.with(|_| ());
        return array_field_ptr!(table_116.with(|v| v.as_pointer()), masks);
    }
    fn do_toupper_17(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return if ((c as i32) >= (('a' as i8) as i32)) && ((c as i32) <= (('z' as i8) as i32)) {
            (((c as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32)) as i8
        } else {
            c
        };
    }
    fn do_toupper_18(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_toupper_17_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                begin.write(__rhs);
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_tolower_19(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return if ((c as i32) >= (('A' as i8) as i32)) && ((c as i32) <= (('Z' as i8) as i32)) {
            (((c as i32) - (('A' as i8) as i32)) + (('a' as i8) as i32)) as i8
        } else {
            c
        };
    }
    fn do_tolower_20(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_tolower_19_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                begin.write(__rhs);
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_widen_21(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return c;
    }
    fn do_widen_22(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_widen_21_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                    )
                };
                to.write(__rhs);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_narrow_23(this: LvalueRef<Const<Self>>, mut c: i8, mut _a1: i8) -> i8 {
        let this = this.const_cast();
        return c;
    }
    fn do_narrow_24(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut other: i8,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while { (begin).clone() } != { (end).clone() } {
            'for_body: {
                let __rhs = {
                    std_ctype_char_::do_narrow_23_virtual(
                        LvalueRef::bind(this.clone()),
                        begin.read(),
                        other,
                    )
                };
                to.write(__rhs);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn __use_table(this: LvalueRef<Self>, mut table: Ptr<u16>) {
        let this = this.as_pointer();
        field!(this, table_).write((table).clone());
    }
}
impl Destructible for std_ctype_char_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        if !((field!(this, owned_).cloned()).is_null()) {
            field!(this, owned_).cloned().delete();
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    pub static id_25: Value<std_locale_id> = Rc::new(RefCell::new({
        let __v: Value<std_locale_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_locale_id::constructor_2(
            __v.as_pointer(),
            std_locale___category { value: (1 as i32) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(584)]
pub struct std_ctype_byname_char_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std_ctype_char_,
    #[offset(32)]
    #[byte_size(32)]
    name_: Vec<i8>,
    #[offset(64)]
    is_classic_: bool,
    #[offset(66)]
    #[byte_size(512)]
    masks_: std___cpp2rust_ctype_table,
}
impl std_ctype_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                std_ctype_byname_char_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        do_toupper_17: |__this, __a0| {
            std_ctype_byname_char_::do_toupper(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<std_ctype_byname_char_>(
                    offset_of_field!(std_ctype_byname_char_, __base),
                )),
                __a0,
            )
        },
        do_toupper_18: |__this, __a0, __a1| {
            std_ctype_char_::do_toupper_18(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_tolower_19: |__this, __a0| {
            std_ctype_byname_char_::do_tolower(
                LvalueRef::bind((__this.const_cast()).derived_ptr::<std_ctype_byname_char_>(
                    offset_of_field!(std_ctype_byname_char_, __base),
                )),
                __a0,
            )
        },
        do_tolower_20: |__this, __a0, __a1| {
            std_ctype_char_::do_tolower_20(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_widen_21: |__this, __a0| {
            std_ctype_char_::do_widen_21(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_widen_22: |__this, __a0, __a1, __a2| {
            std_ctype_char_::do_widen_22(LvalueRef::bind(__this.const_cast()), __a0, __a1, __a2)
        },
        do_narrow_23: |__this, __a0, __a1| {
            std_ctype_char_::do_narrow_23(LvalueRef::bind(__this.const_cast()), __a0, __a1)
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.const_cast()),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub fn do_toupper_virtual(this: LvalueRef<Const<std_ctype_byname_char_>>, __a0: i8) -> i8 {
        std_ctype_char_::do_toupper_17_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn do_tolower_virtual(this: LvalueRef<Const<std_ctype_byname_char_>>, __a0: i8) -> i8 {
        std_ctype_char_::do_tolower_19_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std_ctype_byname_char_ {
    fn delete_virtual(__p: Ptr<std_ctype_byname_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    fn destroy_virtual(this: LvalueRef<std_ctype_byname_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>, mut references: usize) {
        {
            temporary!(__tmp_48: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ctype_byname_char_::constructor_2(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_48 = Rc::new(RefCell::new({
                        let mut __bytes = (name).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                references,
            )
        };
    }
    pub fn constructor_2(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>, mut references: usize) {
        let name = name.const_cast();
        std_ctype_char_::constructor_1(
            field_ptr!(this, __base),
            Ptr::<u16>::null(),
            false,
            references,
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        field!(this, name_).write((*name.upgrade().deref()).clone());
        field!(this, is_classic_)
            .write({ __cpp2rust_is_classic_17(LvalueRef::bind((name).clone())) });
        std___cpp2rust_ctype_table::constructor_1(field_ptr!(this, masks_));
        if !(field!(this, is_classic_).read()) {
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(
                    0,
                    LvalueRef::bind(field_ref!(this, name_).as_pointer())
                )
            );
            {
                std___cpp2rust_ctype_table::use_c_library(LvalueRef::bind(field_ptr!(this, masks_)))
            };
            {
                std_ctype_char_::__use_table(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    array_field_ptr!(field_ptr!(this, masks_), masks),
                )
            };
        }
    }
    fn do_toupper(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        if field!(this, is_classic_).read() {
            return {
                std_ctype_char_::do_toupper_17(LvalueRef::bind(field_ptr!(this, __base)), c)
            };
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return ({
            let mut __tmp_49 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_49)) {
                ((__tmp_49) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_49
            }
        }) as i8;
    }
    fn do_tolower(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        if field!(this, is_classic_).read() {
            return {
                std_ctype_char_::do_tolower_19(LvalueRef::bind(field_ptr!(this, __base)), c)
            };
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return (libcc2rs::ctype::tolower((c as u8) as i32)) as i8;
    }
}
impl Destructible for std_ctype_byname_char_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn __cpp2rust_widen_117(__return: Ptr<Vec<i8>>, mut text: Ptr<i8>) {
    let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_result = DestroyGuard::new(&result);
    'loop_: while ((text.read()) as i32) != (('\0' as i8) as i32) {
        'for_body: {
            {
                let mut __tmp_50 = { (text.read()) as i8 };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_50);
                    (*__b0).push(0)
                })
            };
        }
        text.prefix_inc();
    }
    __return.write((*result.borrow_mut()).take_chars());
    return;
}
pub fn __cpp2rust_from_locale_118(mut text: Ptr<i8>, result: LvalueRef<Vec<i8>>) {
    let result = result.as_pointer();
    {
        let __s = (text).to_c_bytes();
        result.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
}
pub fn __cpp2rust_character_119(mut text: Ptr<i8>, mut other: i8) -> i8 {
    let chars: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_chars = DestroyGuard::new(&chars);
    {
        __cpp2rust_from_locale_118((text).clone(), LvalueRef::bind(chars.as_pointer()))
    };
    return if ((*chars.borrow()).len() - 1) == 1_usize {
        { (*chars.borrow())[0_usize] }
    } else {
        other as i8
    };
}
pub fn __cpp2rust_grouping_120(__return: Ptr<Vec<i8>>, mut grouping: Ptr<i8>) {
    let result: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (grouping).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_result = DestroyGuard::new(&result);
    __return.write(
        if (!((*result.borrow()).len() <= 1))
            && ((({ (*result.borrow())[0_usize] } as i32) <= 0)
                || (({ (*result.borrow())[0_usize] } as i32) == 127))
        {
            vec![0]
        } else {
            (*result.borrow()).clone()
        },
    );
    return;
}
thread_local!(
    pub static id_29: Value<std_locale_id> = Rc::new(RefCell::new({
        let __v: Value<std_locale_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_locale_id::constructor_2(
            __v.as_pointer(),
            std_locale___category { value: (2 as i32) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std_numpunct_char_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_locale_facet,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std_numpunct_char__VTable>,
    #[offset(16)]
    point_: i8,
    #[offset(17)]
    separator_: i8,
    #[offset(24)]
    #[byte_size(32)]
    grouping_: Vec<i8>,
}
pub struct std_numpunct_char__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std_numpunct_char_>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub do_decimal_point: fn(LvalueRef<Const<std_numpunct_char_>>) -> i8,
    pub do_thousands_sep: fn(LvalueRef<Const<std_numpunct_char_>>) -> i8,
    pub do_grouping: fn(LvalueRef<Const<std_numpunct_char_>>, Ptr<Vec<i8>>),
    pub do_truename: fn(LvalueRef<Const<std_numpunct_char_>>, Ptr<Vec<i8>>),
    pub do_falsename: fn(LvalueRef<Const<std_numpunct_char_>>, Ptr<Vec<i8>>),
}
impl std_numpunct_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_char_>(c"NSt7__cxx118numpunctIcEE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_char__VTable = std_numpunct_char__VTable {
        __type: TypeInfo::of::<std_numpunct_char_>(c"NSt7__cxx118numpunctIcEE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        do_decimal_point: |__this| {
            std_numpunct_char_::do_decimal_point(LvalueRef::bind(__this.const_cast()))
        },
        do_thousands_sep: |__this| {
            std_numpunct_char_::do_thousands_sep(LvalueRef::bind(__this.const_cast()))
        },
        do_grouping: |__this, __a0| {
            std_numpunct_char_::do_grouping(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_truename: |__this, __a0| {
            std_numpunct_char_::do_truename(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_falsename: |__this, __a0| {
            std_numpunct_char_::do_falsename(LvalueRef::bind(__this.const_cast()), __a0)
        },
    };
    pub fn do_decimal_point_virtual(this: LvalueRef<Const<std_numpunct_char_>>) -> i8 {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .do_decimal_point;
        __f(this)
    }
    pub fn do_thousands_sep_virtual(this: LvalueRef<Const<std_numpunct_char_>>) -> i8 {
        let __f = this
            .const_cast()
            .with(|__s| __s.__vptr)
            .get()
            .do_thousands_sep;
        __f(this)
    }
    pub fn do_grouping_virtual(this: LvalueRef<Const<std_numpunct_char_>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_grouping;
        __f(this, __a0)
    }
    pub fn do_truename_virtual(this: LvalueRef<Const<std_numpunct_char_>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_truename;
        __f(this, __a0)
    }
    pub fn do_falsename_virtual(this: LvalueRef<Const<std_numpunct_char_>>, __a0: Ptr<Vec<i8>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_falsename;
        __f(this, __a0)
    }
}
impl std_numpunct_char_ {
    fn delete_virtual(__p: Ptr<std_numpunct_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_numpunct_char_ {
    fn destroy_virtual(this: LvalueRef<std_numpunct_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_char_ {
    pub fn constructor_1(this: Ptr<Self>, mut references: usize) {
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        field!(this, point_).write('.' as i8);
        field!(this, separator_).write(',' as i8);
        field!(this, grouping_).write(vec![0]);
    }
    pub fn decimal_point(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return { std_numpunct_char_::do_decimal_point_virtual(LvalueRef::bind(this.clone())) };
    }
    pub fn thousands_sep(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return { std_numpunct_char_::do_thousands_sep_virtual(LvalueRef::bind(this.clone())) };
    }
    pub fn grouping(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_numpunct_char_::do_grouping_virtual(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn truename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_numpunct_char_::do_truename_virtual(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn falsename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_numpunct_char_::do_falsename_virtual(
                LvalueRef::bind(this.clone()),
                __return.clone(),
            )
        };
        return;
    }
    fn do_decimal_point(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return field!(this, point_).read();
    }
    fn do_thousands_sep(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return field!(this, separator_).read();
    }
    fn do_grouping(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).grouping_).clone());
        return;
    }
    fn do_truename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            __cpp2rust_widen_117(__return.clone(), Ptr::<i8>::from_string_literal(b"true"))
        };
        return;
    }
    fn do_falsename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            __cpp2rust_widen_117(__return.clone(), Ptr::<i8>::from_string_literal(b"false"))
        };
        return;
    }
}
impl Destructible for std_numpunct_char_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        field!(this, __vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, grouping_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(56)]
pub struct std_numpunct_byname_char_ {
    #[offset(0)]
    #[byte_size(56)]
    pub __base: std_numpunct_char_,
}
impl std_numpunct_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_byname_char_>(c"NSt7__cxx1115numpunct_bynameIcEE"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base))
                .derived_ptr::<std_numpunct_byname_char_>(offset_of_field!(
                    std_numpunct_byname_char_,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base))
                .derived_ptr::<std_numpunct_byname_char_>(offset_of_field!(
                    std_numpunct_byname_char_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base))
                .derived_ptr::<std_numpunct_byname_char_>(offset_of_field!(
                    std_numpunct_byname_char_,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_char__VTable = std_numpunct_char__VTable {
        __type: TypeInfo::of::<std_numpunct_byname_char_>(c"NSt7__cxx1115numpunct_bynameIcEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_numpunct_byname_char_>(offset_of_field!(
                std_numpunct_byname_char_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_char_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        do_decimal_point: |__this| {
            std_numpunct_char_::do_decimal_point(LvalueRef::bind(__this.const_cast()))
        },
        do_thousands_sep: |__this| {
            std_numpunct_char_::do_thousands_sep(LvalueRef::bind(__this.const_cast()))
        },
        do_grouping: |__this, __a0| {
            std_numpunct_char_::do_grouping(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_truename: |__this, __a0| {
            std_numpunct_char_::do_truename(LvalueRef::bind(__this.const_cast()), __a0)
        },
        do_falsename: |__this, __a0| {
            std_numpunct_char_::do_falsename(LvalueRef::bind(__this.const_cast()), __a0)
        },
    };
}
impl std_numpunct_byname_char_ {
    fn delete_virtual(__p: Ptr<std_numpunct_byname_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_numpunct_byname_char_ {
    fn destroy_virtual(this: LvalueRef<std_numpunct_byname_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_byname_char_ {
    pub fn constructor_2(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>, mut references: usize) {
        let name = name.const_cast();
        std_numpunct_char_::constructor_1(field_ptr!(this, __base), references);
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        if !({ __cpp2rust_is_classic_17(LvalueRef::bind((name).clone())) }) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind((name).clone()))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind((name).clone()))
            );
            let __rhs = {
                __cpp2rust_character_119(libcc2rs::c_nl_langinfo((65536_u32) as i32), '.' as i8)
            };
            field!(field!(this, __base), point_).write(__rhs);
            let mut separator: Ptr<i8> = libcc2rs::c_nl_langinfo((65537_u32) as i32);
            if ((separator.read()) as i32) != (('\0' as i8) as i32) {
                let __rhs = { __cpp2rust_character_119((separator).clone(), ',' as i8) };
                field!(field!(this, __base), separator_).write(__rhs);
                {
                    temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        field!(field!(this, __base), grouping_).write(
                            (temporary!(__tmp_51, {
                                __cpp2rust_grouping_120(
                                    __tmp_51.as_pointer(),
                                    libcc2rs::c_nl_langinfo((65538_u32) as i32),
                                )
                            }))
                            .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                        );
                    }
                };
            }
        }
    }
}
impl Destructible for std_numpunct_byname_char_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn __cpp2rust_has_groups_121(grouping: LvalueRef<Const<Vec<i8>>>) -> bool {
    let grouping = grouping.const_cast();
    return (!((*grouping.upgrade().deref()).len() <= 1))
        && (((index!(grouping, 0_usize).read()) as i32) > 0)
        && (((index!(grouping, 0_usize).read()) as i32) != 127);
}
pub fn __cpp2rust_group_122(
    __return: Ptr<Vec<i8>>,
    digits: LvalueRef<Const<Vec<i8>>>,
    mut separator: i8,
    grouping: LvalueRef<Const<Vec<i8>>>,
) {
    let digits = digits.const_cast();
    let grouping = grouping.const_cast();
    if (*grouping.upgrade().deref()).len() <= 1 {
        __return.write((*digits.upgrade().deref()).clone());
        return;
    }
    let reversed: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_reversed = DestroyGuard::new(&reversed);
    let mut group: usize = 0_usize;
    let mut count: i32 = 0;
    {
        let mut i: usize = (*digits.upgrade().deref()).len() - 1;
        'loop_: while i > 0_usize {
            'for_body: {
                let mut size: i8 = index!(grouping, group).read();
                if ((size as i32) > 0) && ((size as i32) != 127) && (count == (size as i32)) {
                    reversed.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(separator);
                        (*__b0).push(0)
                    });
                    count = 0;
                    if { (group).wrapping_add(1_usize) } < {
                        (*grouping.upgrade().deref()).len() - 1
                    } {
                        group.prefix_inc();
                    }
                }
                {
                    let mut __tmp_52 = { index!(digits, (i).wrapping_sub(1_usize)).read() };
                    reversed.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_52);
                        (*__b0).push(0)
                    })
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_53: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_53 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_123(
                __return.clone(),
                { basic_string_rbegin_124(LvalueRef::bind(reversed.as_pointer())) },
                { basic_string_rend_125(LvalueRef::bind(reversed.as_pointer())) },
                LvalueRef::bind(__tmp_53.as_pointer()),
            )
        }
    };
    return;
}
pub fn __cpp2rust_check_groups_126(
    sizes: LvalueRef<Const<CxxVector<i32>>>,
    grouping: LvalueRef<Const<Vec<i8>>>,
) -> bool {
    let sizes = sizes.const_cast();
    let grouping = grouping.const_cast();
    let mut group: usize = 0_usize;
    {
        let mut i: usize = (*sizes.upgrade().deref()).size();
        'loop_: while i > 0_usize {
            'for_body: {
                let mut size: i8 = index!(grouping, group).read();
                if ((size as i32) <= 0) || ((size as i32) == 127) {
                    return i == 1_usize;
                }
                if if i == 1_usize {
                    ({ ({ (*sizes.upgrade().deref()).element(0_usize) }).read() } > { size as i32 })
                } else {
                    ({ ({ (*sizes.upgrade().deref()).element((i).wrapping_sub(1_usize)) }).read() }
                        != { size as i32 })
                } {
                    return false;
                }
                if { (group).wrapping_add(1_usize) } < { (*grouping.upgrade().deref()).len() - 1 } {
                    group.prefix_inc();
                }
            }
            i.prefix_dec();
        }
    }
    return true;
}
pub fn __cpp2rust_put_127(
    out: std_ostreambuf_iterator_char__std_char_traits_char__,
    stream: LvalueRef<std_ios_base>,
    mut fill: i8,
    text: LvalueRef<Const<Vec<i8>>>,
    mut prefix: usize,
) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
    let stream = stream.as_pointer();
    let text = text.const_cast();
    let out: Value<std_ostreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(out));
    let mut width: isize = { std_ios_base::width_11(LvalueRef::bind((stream).clone())) };
    let mut padding: usize = if ({ width } > { ((*text.upgrade().deref()).len() - 1) as isize }) {
        (width as usize).wrapping_sub((*text.upgrade().deref()).len() - 1)
    } else {
        0_usize
    };
    {
        std_ios_base::width_12(LvalueRef::bind((stream).clone()), 0_isize)
    };
    let mut adjust: std__Ios_Fmtflags = {
        operator_bitand_45(
            { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
            176 as std__Ios_Fmtflags,
        )
    };
    let mut before: usize = if (adjust as i32) == ((32 as std__Ios_Fmtflags) as i32) {
        (*text.upgrade().deref()).len() - 1
    } else {
        if (adjust as i32) == ((16 as std__Ios_Fmtflags) as i32) {
            prefix
        } else {
            0_usize
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } <= { (*text.upgrade().deref()).len() - 1 } {
            'for_body: {
                if i == before {
                    'loop_: while padding > 0_usize {
                        'for_body: {
                            std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind((  { std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , fill , ) ;
                            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(
                                LvalueRef::bind(out.as_pointer()),
                            );
                        }
                        padding.prefix_dec();
                    }
                }
                if { i } < { (*text.upgrade().deref()).len() - 1 } {
                    std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind((  { std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) ,   index!(text, i ) .read()   , ) ;
                    std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(
                        LvalueRef::bind(out.as_pointer()),
                    );
                }
            }
            i.prefix_inc();
        }
    }
    return (*out.borrow()).clone();
}
thread_local!(
    pub static id_27: Value<std_locale_id> = Rc::new(RefCell::new({
        let __v: Value<std_locale_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_locale_id::constructor_2(
            __v.as_pointer(),
            std_locale___category { value: (2 as i32) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_locale_facet,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr:
        VPtr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable>,
}
pub struct std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub do_put_11: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_12: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_13: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_14: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_15: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_16: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_17: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_18: fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        i8,
        AnyPtr,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
        >(c"St7num_putIcSt19ostreambuf_iteratorIcSt11char_traitsIcEEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1:
        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable =
        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable {
            __type: TypeInfo::of::<
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
            >(c"St7num_putIcSt19ostreambuf_iteratorIcSt11char_traitsIcEEE"),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                None
            },
            do_put_11: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_11(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_12: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_13: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_13(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_14: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_14(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_15: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_15(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_16: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_16(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_17: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_17(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
            do_put_18: |__this, __a0, __a1, __a2, __a3| {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_18(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                )
            },
        };
    pub fn do_put_11_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_11;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_12_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_12;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_13_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_13;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_14_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_14;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_15_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_15;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_16_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_16;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_17_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_17;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub fn do_put_18_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i8,
        __a3: AnyPtr,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_put_18;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    fn delete_virtual(
        __p: Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    fn destroy_virtual(
        this: LvalueRef<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    pub fn constructor_1(this: Ptr<Self>, mut references: usize) {
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        field!(this, __vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
    }
    pub fn put_2(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_11_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , )
        };
    }
    pub fn put_3(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , )
        };
    }
    pub fn put_5(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_14_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , )
        };
    }
    pub fn put_7(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_16_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , )
        };
    }
    fn do_put_11(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        if (({
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                1 as std__Ios_Fmtflags,
            )
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            return {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill ,   value as i64   , )
            };
        }
        let names: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        return {
            temporary!(__tmp_54: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_54,
                    if value {
                        {
                            std_numpunct_char_::truename(
                                LvalueRef::bind((names).clone()),
                                __tmp_54.as_pointer(),
                            )
                        };
                    } else {
                        {
                            std_numpunct_char_::falsename(
                                LvalueRef::bind((names).clone()),
                                __tmp_54.as_pointer(),
                            )
                        };
                    }
                );
                __cpp2rust_put_127(
                    out,
                    LvalueRef::bind((stream).clone()),
                    fill,
                    LvalueRef::bind(__tmp_54.as_pointer()),
                    0_usize,
                )
            }
        };
    }
    fn do_put_12(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
            )
        };
    }
    fn do_put_13(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
            )
        };
    }
    fn do_put_14(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
                Ptr::<i8>::from_string_literal(b""),
            )
        };
    }
    fn do_put_15(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
                Ptr::<i8>::from_string_literal(b""),
            )
        };
    }
    fn do_put_16(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_24_double ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , Ptr::<i8 >::from_string_literal(b"" ) , )
        };
    }
    fn do_put_17(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_24_long_double ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , Ptr::<i8 >::from_string_literal(b"L" ) , )
        };
    }
    fn do_put_18(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: AnyPtr,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut flags: std__Ios_Fmtflags =
            { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) };
        {
            std_ios_base::flags_5(LvalueRef::bind((stream).clone()), {
                operator_bitor_46(
                    {
                        operator_bitor_46(
                            {
                                operator_bitand_45(flags, {
                                    operator_bitnot_47({
                                        operator_bitor_46(
                                            74 as std__Ios_Fmtflags,
                                            16384 as std__Ios_Fmtflags,
                                        )
                                    })
                                })
                            },
                            8 as std__Ios_Fmtflags,
                        )
                    },
                    512 as std__Ios_Fmtflags,
                )
            })
        };
        out = {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                (out).clone(),
                LvalueRef::bind((stream).clone()),
                fill,
                value.to_int() as u64,
                Ptr::<i8>::from_string_literal(b""),
            )
        };
        {
            std_ios_base::flags_5(LvalueRef::bind((stream).clone()), flags)
        };
        return out;
    }
    fn __has(stream: LvalueRef<std_ios_base>, mut flag: std__Ios_Fmtflags) -> bool {
        let stream = stream.as_pointer();
        return (({
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                flag,
            )
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32);
    }
    fn __put_signed(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut base: std__Ios_Fmtflags = {
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        if ((base as i32) == ((64 as std__Ios_Fmtflags) as i32))
            || ((base as i32) == ((8 as std__Ios_Fmtflags) as i32))
        {
            return {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill ,   { std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__to_unsigned ( value , ) }   , Ptr::<i8 >::from_string_literal(b"" ) , )
            };
        }
        let mut magnitude: u64 = value as u64;
        if value < 0_i64 {
            return {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , ( 0_u64 ) . wrapping_sub ( magnitude ) , Ptr::<i8 >::from_string_literal(b"-" ) , )
            };
        }
        return {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                magnitude,
                if {
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                        LvalueRef::bind((stream).clone()),
                        2048 as std__Ios_Fmtflags,
                    )
                } {
                    Ptr::<i8>::from_string_literal(b"+")
                } else {
                    Ptr::<i8>::from_string_literal(b"")
                },
            )
        };
    }
    fn __to_unsigned(mut value: i64) -> u64 {
        return value as u64;
    }
    fn __widen(
        __return: Ptr<Vec<i8>>,
        kinds: LvalueRef<Const<std_ctype_char_>>,
        mut text: Ptr<i8>,
    ) {
        let kinds = kinds.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        'loop_: while ((text.read()) as i32) != (('\0' as i8) as i32) {
            'for_body: {
                {
                    let mut __tmp_55 = {
                        { std_ctype_char_::widen_10(LvalueRef::bind((kinds).clone()), text.read()) }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_55);
                        (*__b0).push(0)
                    })
                };
            }
            text.prefix_inc();
        }
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    fn __put_integer(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: u64,
        mut sign: Ptr<i8>,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut base: std__Ios_Fmtflags = {
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_34(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let mut upper: bool = {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                16384 as std__Ios_Fmtflags,
            )
        };
        let mut radix: u32 = if (base as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (base as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                10
            }
        } as u32;
        object!(prefix, Vec<i8>, |prefix| ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen(
                prefix.clone(),
                LvalueRef::bind((kinds).clone()),
                (sign).clone(),
            )
        }));
        let mut has_base: bool = (value != 0_u64)
            && ({
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                    LvalueRef::bind((stream).clone()),
                    512 as std__Ios_Fmtflags,
                )
            });
        if (has_base) && (radix == 16_u32) {
            {
                temporary!(__tmp_56: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*prefix.borrow_mut()) = (temporary!(__tmp_56,   { std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen ( __tmp_56.as_pointer() , LvalueRef ::bind ( (kinds ).clone() ) , if upper { Ptr::<i8 >::from_string_literal(b"0X" ) } else { Ptr::<i8 >::from_string_literal(b"0x" ) } , ) }   ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ;
                }
            };
        }
        let reversed: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_reversed = DestroyGuard::new(&reversed);
        let mut __do_while = true;
        'loop_: while __do_while || (value != 0_u64) {
            __do_while = false;
            let mut digit: u32 = ((value).wrapping_rem(radix as u64)) as u32;
            {
                let mut __tmp_57 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            if digit < 10_u32 {
                                (('0' as i8) as u32).wrapping_add(digit)
                            } else {
                                ((if upper { 'A' as i8 } else { 'a' as i8 }) as u32)
                                    .wrapping_add((digit).wrapping_sub(10_u32))
                            } as i8,
                        )
                    }
                };
                reversed.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_57);
                    (*__b0).push(0)
                })
            };
            value = { (value).wrapping_div(radix as u64) };
        }
        object!(digits, Vec<i8>, |digits| {
            temporary!(__tmp_58: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_58 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_123(
                    digits.clone(),
                    { basic_string_rbegin_124(LvalueRef::bind(reversed.as_pointer())) },
                    { basic_string_rend_125(LvalueRef::bind(reversed.as_pointer())) },
                    LvalueRef::bind(__tmp_58.as_pointer()),
                )
            }
        });
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        {
            temporary!(__tmp_60: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_59: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                (*digits.borrow_mut()) = (temporary!(__tmp_59, {
                    let _separator: i8 =
                        { std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) };
                    temporary!(__tmp_60, {
                        std_numpunct_char_::grouping(
                            LvalueRef::bind((marks).clone()),
                            __tmp_60.as_pointer(),
                        )
                    });
                    __cpp2rust_group_122(
                        __tmp_59.as_pointer(),
                        LvalueRef::bind(digits.as_pointer()),
                        _separator,
                        LvalueRef::bind(__tmp_60.as_pointer()),
                    )
                }))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
            }
        };
        if (has_base) && (radix == 8_u32) {
            {
                temporary!(__tmp_62: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_61: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_61,
                            Constructor::construct(
                                __tmp_61.as_pointer(),
                                ((temporary!(
                                    __tmp_62 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                        digits.decay()
                                    )))
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_128(
                            __v.as_pointer(),
                            LvalueRef::bind(digits.as_pointer()),
                            ParameterObject::bind(__tmp_61.as_pointer()),
                            {
                                std_ctype_char_::widen_10(
                                    LvalueRef::bind((kinds).clone()),
                                    '0' as i8,
                                )
                            },
                        )
                    };
                }
            };
        }
        return {
            temporary!(__tmp_63: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_63 = Rc::new(RefCell::new({
                        let mut __s = { (*prefix.borrow()).clone() };
                        __s.append_chars((*digits.borrow()).chars());
                        __s
                    }))
                );
                __cpp2rust_put_127(
                    out,
                    LvalueRef::bind((stream).clone()),
                    fill,
                    LvalueRef::bind(__tmp_63.as_pointer()),
                    { (*prefix.borrow()).len() - 1 },
                )
            }
        };
    }
    fn __put_float_24_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
        mut length: Ptr<i8>,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut kind: std__Ios_Fmtflags = {
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                260 as std__Ios_Fmtflags,
            )
        };
        let mut upper: bool = {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                16384 as std__Ios_Fmtflags,
            )
        };
        let mut is_hex: bool = (kind as i32) == ((260 as std__Ios_Fmtflags) as i32);
        let format: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"%")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_format = DestroyGuard::new(&format);
        if {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                2048 as std__Ios_Fmtflags,
            )
        } {
            {
                (*format.borrow_mut()).append_chars(&['+' as i8]);
            };
        }
        if {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                1024 as std__Ios_Fmtflags,
            )
        } {
            {
                (*format.borrow_mut()).append_chars(&['#' as i8]);
            };
        }
        if !(is_hex) {
            {
                let __s = (Ptr::<i8>::from_string_literal(b".*")).to_c_bytes();
                (*format.borrow_mut()).append_chars(&__s);
            };
        }
        {
            let __s = (length).to_c_bytes();
            (*format.borrow_mut()).append_chars(&__s);
        };
        {
            let mut __tmp_64 = {
                if is_hex {
                    if upper { 'A' as i8 } else { 'a' as i8 }
                } else {
                    if (kind as i32) == ((4 as std__Ios_Fmtflags) as i32) {
                        if upper { 'F' as i8 } else { 'f' as i8 }
                    } else {
                        if (kind as i32) == ((256 as std__Ios_Fmtflags) as i32) {
                            if upper { 'E' as i8 } else { 'e' as i8 }
                        } else {
                            if upper { 'G' as i8 } else { 'g' as i8 }
                        }
                    }
                }
            };
            (*format.borrow_mut()).append_chars(&[__tmp_64]);
        };
        let mut precision: i32 =
            ({ std_ios_base::precision_9(LvalueRef::bind((stream).clone())) }) as i32;
        let mut size: i32 = if is_hex {
            {
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (0_usize) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (0_usize) - 1);
                    (Ptr::<i8>::null()).write_c_bytes(&__b[..__n]);
                    elem!(Ptr::<i8>::null(), __n).write(0);
                }
                __b.len() as i32
            }
        } else {
            {
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (0_usize) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (0_usize) - 1);
                    (Ptr::<i8>::null()).write_c_bytes(&__b[..__n]);
                    elem!(Ptr::<i8>::null(), __n).write(0);
                }
                __b.len() as i32
            }
        };
        object!(mut text, CxxVector<i8>, |text| CxxVector::construct(
            text,
            ((size as usize).wrapping_add(1_usize),)
        ));
        if is_hex {
            {
                let mut __tmp_65 = { (text).data() };
                let mut __tmp_66 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (__tmp_66) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_66) - 1);
                    (__tmp_65).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_65, __n).write(0);
                }
                __b.len() as i32
            };
        } else {
            {
                let mut __tmp_67 = { (text).data() };
                let mut __tmp_68 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (__tmp_68) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_68) - 1);
                    (__tmp_67).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_67, __n).write(0);
                }
                __b.len() as i32
            };
        }
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_34(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        if ((((text).element(0_usize).read()) as i32) == (('-' as i8) as i32))
            || ((((text).element(0_usize).read()) as i32) == (('+' as i8) as i32))
        {
            {
                let mut __tmp_69 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_69);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        if (is_hex)
            && ((end).wrapping_sub(next) > 2_usize)
            && ((((text).element(next).read()) as i32) == (('0' as i8) as i32))
            && (((((text).element((next).wrapping_add(1_usize)).read()) as i32)
                == (('x' as i8) as i32))
                || ((((text).element((next).wrapping_add(1_usize)).read()) as i32)
                    == (('X' as i8) as i32)))
        {
            {
                let mut __tmp_70 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_70);
                    (*__b0).push(0)
                })
            };
            {
                let mut __tmp_71 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element((next).wrapping_add(1_usize)).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_71);
                    (*__b0).push(0)
                })
            };
            next = { (next).wrapping_add(2_usize) };
        }
        let mut prefix: usize = (*result.borrow()).len() - 1;
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let digits: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_digits = DestroyGuard::new(&digits);
        'loop_: while (next < end)
            && ((((text).element(next).read()) as i32) >= (('0' as i8) as i32))
            && ((((text).element(next).read()) as i32) <= (('9' as i8) as i32))
        {
            {
                let mut __tmp_72 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                digits.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_72);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_74: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_73 = {
                    if is_hex {
                        (*digits.borrow()).clone()
                    } else {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let _separator: i8 = {
                                    std_numpunct_char_::thousands_sep(LvalueRef::bind(
                                        (marks).clone(),
                                    ))
                                };
                                temporary!(__tmp_74, {
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind((marks).clone()),
                                        __tmp_74.as_pointer(),
                                    )
                                });
                                __cpp2rust_group_122(
                                    __v.as_pointer(),
                                    LvalueRef::bind(digits.as_pointer()),
                                    _separator,
                                    LvalueRef::bind(__tmp_74.as_pointer()),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                };
                (*result.borrow_mut()).append_chars((__tmp_73).chars());
            }
        };
        if (next < end)
            && (!((*digits.borrow()).len() <= 1))
            && ((((text).element(next).read()) as i32) != (('e' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('E' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('p' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('P' as i8) as i32))
        {
            {
                let mut __tmp_75 =
                    { { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) } };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_75);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        'loop_: while next < end {
            'for_body: {
                {
                    let mut __tmp_76 = {
                        {
                            std_ctype_char_::widen_10(
                                LvalueRef::bind((kinds).clone()),
                                (text).element(next).read(),
                            )
                        }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_76);
                        (*__b0).push(0)
                    })
                };
            }
            next.prefix_inc();
        }
        return {
            __cpp2rust_put_127(
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                LvalueRef::bind(result.as_pointer()),
                prefix,
            )
        };
    }
    fn __put_float_24_long_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
        mut length: Ptr<i8>,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut kind: std__Ios_Fmtflags = {
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                260 as std__Ios_Fmtflags,
            )
        };
        let mut upper: bool = {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                16384 as std__Ios_Fmtflags,
            )
        };
        let mut is_hex: bool = (kind as i32) == ((260 as std__Ios_Fmtflags) as i32);
        let format: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"%")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_format = DestroyGuard::new(&format);
        if {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                2048 as std__Ios_Fmtflags,
            )
        } {
            {
                (*format.borrow_mut()).append_chars(&['+' as i8]);
            };
        }
        if {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                1024 as std__Ios_Fmtflags,
            )
        } {
            {
                (*format.borrow_mut()).append_chars(&['#' as i8]);
            };
        }
        if !(is_hex) {
            {
                let __s = (Ptr::<i8>::from_string_literal(b".*")).to_c_bytes();
                (*format.borrow_mut()).append_chars(&__s);
            };
        }
        {
            let __s = (length).to_c_bytes();
            (*format.borrow_mut()).append_chars(&__s);
        };
        {
            let mut __tmp_77 = {
                if is_hex {
                    if upper { 'A' as i8 } else { 'a' as i8 }
                } else {
                    if (kind as i32) == ((4 as std__Ios_Fmtflags) as i32) {
                        if upper { 'F' as i8 } else { 'f' as i8 }
                    } else {
                        if (kind as i32) == ((256 as std__Ios_Fmtflags) as i32) {
                            if upper { 'E' as i8 } else { 'e' as i8 }
                        } else {
                            if upper { 'G' as i8 } else { 'g' as i8 }
                        }
                    }
                }
            };
            (*format.borrow_mut()).append_chars(&[__tmp_77]);
        };
        let mut precision: i32 =
            ({ std_ios_base::precision_9(LvalueRef::bind((stream).clone())) }) as i32;
        let mut size: i32 = if is_hex {
            {
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (0_usize) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (0_usize) - 1);
                    (Ptr::<i8>::null()).write_c_bytes(&__b[..__n]);
                    elem!(Ptr::<i8>::null(), __n).write(0);
                }
                __b.len() as i32
            }
        } else {
            {
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (0_usize) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (0_usize) - 1);
                    (Ptr::<i8>::null()).write_c_bytes(&__b[..__n]);
                    elem!(Ptr::<i8>::null(), __n).write(0);
                }
                __b.len() as i32
            }
        };
        object!(mut text, CxxVector<i8>, |text| CxxVector::construct(
            text,
            ((size as usize).wrapping_add(1_usize),)
        ));
        if is_hex {
            {
                let mut __tmp_78 = { (text).data() };
                let mut __tmp_79 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (__tmp_79) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_79) - 1);
                    (__tmp_78).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_78, __n).write(0);
                }
                __b.len() as i32
            };
        } else {
            {
                let mut __tmp_80 = { (text).data() };
                let mut __tmp_81 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (__tmp_81) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_81) - 1);
                    (__tmp_80).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_80, __n).write(0);
                }
                __b.len() as i32
            };
        }
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_34(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        if ((((text).element(0_usize).read()) as i32) == (('-' as i8) as i32))
            || ((((text).element(0_usize).read()) as i32) == (('+' as i8) as i32))
        {
            {
                let mut __tmp_82 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_82);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        if (is_hex)
            && ((end).wrapping_sub(next) > 2_usize)
            && ((((text).element(next).read()) as i32) == (('0' as i8) as i32))
            && (((((text).element((next).wrapping_add(1_usize)).read()) as i32)
                == (('x' as i8) as i32))
                || ((((text).element((next).wrapping_add(1_usize)).read()) as i32)
                    == (('X' as i8) as i32)))
        {
            {
                let mut __tmp_83 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_83);
                    (*__b0).push(0)
                })
            };
            {
                let mut __tmp_84 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element((next).wrapping_add(1_usize)).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_84);
                    (*__b0).push(0)
                })
            };
            next = { (next).wrapping_add(2_usize) };
        }
        let mut prefix: usize = (*result.borrow()).len() - 1;
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let digits: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_digits = DestroyGuard::new(&digits);
        'loop_: while (next < end)
            && ((((text).element(next).read()) as i32) >= (('0' as i8) as i32))
            && ((((text).element(next).read()) as i32) <= (('9' as i8) as i32))
        {
            {
                let mut __tmp_85 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                digits.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_85);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_87: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_86 = {
                    if is_hex {
                        (*digits.borrow()).clone()
                    } else {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                let _separator: i8 = {
                                    std_numpunct_char_::thousands_sep(LvalueRef::bind(
                                        (marks).clone(),
                                    ))
                                };
                                temporary!(__tmp_87, {
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind((marks).clone()),
                                        __tmp_87.as_pointer(),
                                    )
                                });
                                __cpp2rust_group_122(
                                    __v.as_pointer(),
                                    LvalueRef::bind(digits.as_pointer()),
                                    _separator,
                                    LvalueRef::bind(__tmp_87.as_pointer()),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                };
                (*result.borrow_mut()).append_chars((__tmp_86).chars());
            }
        };
        if (next < end)
            && (!((*digits.borrow()).len() <= 1))
            && ((((text).element(next).read()) as i32) != (('e' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('E' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('p' as i8) as i32))
            && ((((text).element(next).read()) as i32) != (('P' as i8) as i32))
        {
            {
                let mut __tmp_88 =
                    { { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) } };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_88);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        'loop_: while next < end {
            'for_body: {
                {
                    let mut __tmp_89 = {
                        {
                            std_ctype_char_::widen_10(
                                LvalueRef::bind((kinds).clone()),
                                (text).element(next).read(),
                            )
                        }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_89);
                        (*__b0).push(0)
                    })
                };
            }
            next.prefix_inc();
        }
        return {
            __cpp2rust_put_127(
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                LvalueRef::bind(result.as_pointer()),
                prefix,
            )
        };
    }
}
impl Destructible for std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        field!(this, __vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    pub static id_33: Value<std_locale_id> = Rc::new(RefCell::new({
        let __v: Value<std_locale_id> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_locale_id::constructor_2(
            __v.as_pointer(),
            std_locale___category { value: (2 as i32) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_locale_facet,
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr:
        VPtr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____VTable>,
}
pub struct std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub do_get_14: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<bool>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_15: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_16: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_17: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<u16>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_18: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<u32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_19: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_20: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_21: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<f32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_22: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_23: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
    pub do_get_24: fn(
        LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>>,
        std_istreambuf_iterator_char__std_char_traits_char__,
        std_istreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        LvalueRef<std__Ios_Iostate>,
        LvalueRef<AnyPtr>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__,
}
impl std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
        >(c"St7num_getIcSt19istreambuf_iteratorIcSt11char_traitsIcEEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1:
        std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____VTable =
        std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____VTable {
            __type: TypeInfo::of::<
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
            >(c"St7num_getIcSt19istreambuf_iteratorIcSt11char_traitsIcEEE"),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                None
            },
            do_get_14: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_14(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
            do_get_15: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_15(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
            do_get_16: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_16(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
            do_get_17: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_17(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
            do_get_18: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_18(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
            do_get_19: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_19(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
            do_get_20: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_20(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
            do_get_21: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_21(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
            do_get_22: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_22(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
            do_get_23: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_23(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
            do_get_24: |__this, __a0, __a1, __a2, __a3, __a4| {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_24(
                    LvalueRef::bind(__this.const_cast()),
                    __a0,
                    __a1,
                    __a2,
                    __a3,
                    __a4,
                )
            },
        };
    pub fn do_get_14_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<bool>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_14;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub fn do_get_15_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_15;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub fn do_get_16_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_16;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub fn do_get_17_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<u16>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_17;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub fn do_get_18_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<u32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_18;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub fn do_get_19_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_19;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub fn do_get_20_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_20;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub fn do_get_21_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<f32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_21;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub fn do_get_22_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_22;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub fn do_get_23_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_23;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
    pub fn do_get_24_virtual(
        this: LvalueRef<
            Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_istreambuf_iterator_char__std_char_traits_char__,
        __a1: std_istreambuf_iterator_char__std_char_traits_char__,
        __a2: LvalueRef<std_ios_base>,
        __a3: LvalueRef<std__Ios_Iostate>,
        __a4: LvalueRef<AnyPtr>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().do_get_24;
        __f(this, __a0, __a1, __a2, __a3, __a4)
    }
}
impl std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    fn delete_virtual(
        __p: Ptr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    fn destroy_virtual(
        this: LvalueRef<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    pub fn constructor_1(this: Ptr<Self>, mut references: usize) {
        std_locale_facet::constructor_2(field_ptr!(this, __base), references);
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        field!(this, __vptr).write(VPtr::new(
            &std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
    }
    pub fn get_3(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        return {
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_15_virtual ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        };
    }
    fn do_get_14(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<bool>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let end: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(end));
        if (({
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                1 as std__Ios_Fmtflags,
            )
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            let number: Value<i64> = Rc::new(RefCell::new(-1_i32 as i64));
            MoveAssignable::move_assign((in_ .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(  { std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_15_virtual ( LvalueRef::bind(this.clone()) , { ( *in_.borrow()  ).clone()  } , { ( *end.borrow()  ).clone()  } , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( number .as_pointer() ) , ) }   ))).as_pointer()).bind_rvalue()).as_pointer() ;
            value.write({ (*number.borrow()) != 0_i64 });
            if ((*number.borrow()) != 0_i64) && ((*number.borrow()) != 1_i64) {
                let __rhs = {
                    operator_bitor_55(4 as std__Ios_Iostate, {
                        operator_bitand_54(state.read(), 2 as std__Ios_Iostate)
                    })
                };
                state.write(__rhs);
            }
            return (*in_.borrow()).clone();
        }
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(yes, Vec<i8>, |yes| ({
            std_numpunct_char_::truename(LvalueRef::bind((marks).clone()), yes.clone())
        }));
        object!(no, Vec<i8>, |no| ({
            std_numpunct_char_::falsename(LvalueRef::bind((marks).clone()), no.clone())
        }));
        let mut may_be_yes: bool = true;
        let mut may_be_no: bool = true;
        let mut at_end: bool = false;
        let mut n: usize = 0_usize;
        'loop_: while ((may_be_yes) && (n < ((*yes.borrow()).len() - 1)))
            || ((may_be_no) && (n < ((*no.borrow()).len() - 1)))
        {
            if {
                operator_eq_101(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            } {
                at_end = true;
                break;
            }
            let mut c: i8 = {
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            };
            let mut next_yes: bool = (may_be_yes)
                && (n < ((*yes.borrow()).len() - 1))
                && (({ (*yes.borrow())[n] } as i32) == (c as i32));
            let mut next_no: bool = (may_be_no)
                && (n < ((*no.borrow()).len() - 1))
                && (({ (*no.borrow())[n] } as i32) == (c as i32));
            if (!(next_yes)) && (!(next_no)) {
                break;
            }
            may_be_yes = next_yes;
            may_be_no = next_no;
            n.prefix_inc();
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        let mut is_yes: bool = (may_be_yes) && (n == ((*yes.borrow()).len() - 1)) && (n != 0_usize);
        let mut is_no: bool = (may_be_no) && (n == ((*no.borrow()).len() - 1)) && (n != 0_usize);
        value.write((is_yes) && (!(is_no)));
        state.write(if (is_yes as i32) != (is_no as i32) {
            goodbit_81.with(|rc| *rc.borrow())
        } else {
            failbit_80.with(|rc| *rc.borrow())
        });
        if at_end {
            operator_bitor_assign_57(LvalueRef::bind((state).clone()), 2 as std__Ios_Iostate);
        }
        return (*in_.borrow()).clone();
    }
    fn do_get_15(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        return {
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_long ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        };
    }
    fn do_get_16(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        return {
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_long_long ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        };
    }
    fn do_get_17(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u16>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        return {
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_short ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        };
    }
    fn do_get_18(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        return {
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_int ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        };
    }
    fn do_get_19(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        return {
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_long ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        };
    }
    fn do_get_20(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        return {
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_long_long ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        };
    }
    fn do_get_21(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        return {
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_float_30_float ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        };
    }
    fn do_get_22(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        return {
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_float_30_double ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        };
    }
    fn do_get_23(
        this: LvalueRef<Const<Self>>,
        mut in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        return {
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_float_30_long_double ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        };
    }
    fn do_get_24(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        mut end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<AnyPtr>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let mut flags: std__Ios_Fmtflags =
            { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) };
        {
            std_ios_base::flags_5(LvalueRef::bind((stream).clone()), {
                operator_bitor_46(
                    { operator_bitand_45(flags, { operator_bitnot_47(74 as std__Ios_Fmtflags) }) },
                    8 as std__Ios_Fmtflags,
                )
            })
        };
        let address: Value<u64> = Rc::new(RefCell::new(0_u64));
        MoveAssignable::move_assign((in_ .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(  { std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_long ( LvalueRef::bind(this.clone()) , { ( *in_.borrow()  ).clone()  } , (end ).clone() , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( address .as_pointer() ) , ) }   ))).as_pointer()).bind_rvalue()).as_pointer() ;
        {
            std_ios_base::flags_5(LvalueRef::bind((stream).clone()), flags)
        };
        value.write({ <AnyPtr>::from_int((*address.borrow()) as usize) });
        return (*in_.borrow()).clone();
    }
    fn __digit(mut c: i8) -> i32 {
        if ((c as i32) >= ((('0' as i8) as i8) as i32))
            && ((c as i32) <= ((('9' as i8) as i8) as i32))
        {
            return (c as i32) - ((('0' as i8) as i8) as i32);
        }
        if ((c as i32) >= ((('a' as i8) as i8) as i32))
            && ((c as i32) <= ((('f' as i8) as i8) as i32))
        {
            return ((c as i32) - ((('a' as i8) as i8) as i32)) + 10;
        }
        if ((c as i32) >= ((('A' as i8) as i8) as i32))
            && ((c as i32) <= ((('F' as i8) as i8) as i32))
        {
            return ((c as i32) - ((('A' as i8) as i8) as i32)) + 10;
        }
        return 99;
    }
    fn __parse_27(mut text: Ptr<i8>, mut end: Ptr<Ptr<i8>>, value: LvalueRef<f32>) {
        let value = value.as_pointer();
        let __rhs = libcc2rs::c_strtof((text).clone(), (end).clone());
        value.write(__rhs);
    }
    fn __parse_28(mut text: Ptr<i8>, mut end: Ptr<Ptr<i8>>, value: LvalueRef<f64>) {
        let value = value.as_pointer();
        let __rhs = libcc2rs::c_strtod((text).clone(), (end).clone());
        value.write(__rhs);
    }
    fn __parse_29(mut text: Ptr<i8>, mut end: Ptr<Ptr<i8>>, value: LvalueRef<f64>) {
        let value = value.as_pointer();
        let __rhs = libcc2rs::c_strtod((text).clone(), (end).clone());
        value.write(__rhs);
    }
    fn __get_integer_26_long(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let end: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(end));
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, Vec<i8>, |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let has_groups: Value<bool> = Rc::new(RefCell::new({
            __cpp2rust_has_groups_121(LvalueRef::bind(grouping.as_pointer()))
        }));
        let separator: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone()))
        }));
        let point: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone()))
        }));
        let mut basefield: std__Ios_Fmtflags = {
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let is_mark: Value<FnPtr<fn(i8) -> bool>> = Rc::new(RefCell::new(lambda!(
            {
                let has_groups: Ptr<bool> = has_groups.as_pointer();
                let separator: Ptr<i8> = separator.as_pointer();
                let point: Ptr<i8> = point.as_pointer();
            },
            |mut c: i8| -> bool {
                return ((has_groups.read()) && ((c as i32) == ((separator.read()) as i32)))
                    || ((c as i32) == ((point.read()) as i32));
            }
        )));
        let mut negative: bool = false;
        if {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            let mut c: i8 = {
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            };
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (!({ (*is_mark.borrow()).call(c) }))
            {
                negative = (c as i32) == ((('-' as i8) as i8) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) && ((({
            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(LvalueRef::bind(
                in_.as_pointer(),
            ))
        }) as i32)
            == ((('0' as i8) as i8) as i32))
            && (base != 10)
            && (!({
                (*is_mark.borrow()).call({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                })
            }))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_102(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
                && (!({
                    (*is_mark.borrow()).call({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    })
                }))
                && (((({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                }) as i32)
                    == ((('x' as i8) as i8) as i32))
                    || ((({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    }) as i32)
                        == ((('X' as i8) as i8) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if base == 0 {
                base = 8;
            } else if base == 16 {
                group = 1;
            }
        }
        if base == 0 {
            base = 10;
        }
        let mut is_signed: bool = true;
        let mut max: u64 = (<i64>::MAX) as u64;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| CxxVector::construct(
            groups.clone(),
            ()
        ));
        'loop_: while {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            'for_body: {
                let mut c: i8 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                };
                if (*has_groups.borrow()) && ((c as i32) == ((*separator.borrow()) as i32)) {
                    if group == 0 {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == ((*point.borrow()) as i32) {
                    break 'loop_;
                }
                let mut digit: i32 = {
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                };
                if digit >= base {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if number > ((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
            if !({
                __cpp2rust_check_groups_126(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write(4 as std__Ios_Iostate);
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_i64);
            state.write(4 as std__Ios_Iostate);
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <i64>::MIN
            } else {
                <i64>::MAX
            };
            value.write(__rhs);
            state.write(4 as std__Ios_Iostate);
        } else {
            value.write(if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            } as i64);
        }
        if {
            operator_eq_101(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            operator_bitor_assign_57(LvalueRef::bind((state).clone()), 2 as std__Ios_Iostate);
        }
        return (*in_.borrow()).clone();
    }
    fn __get_integer_26_long_long(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<i64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let end: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(end));
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, Vec<i8>, |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let has_groups: Value<bool> = Rc::new(RefCell::new({
            __cpp2rust_has_groups_121(LvalueRef::bind(grouping.as_pointer()))
        }));
        let separator: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone()))
        }));
        let point: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone()))
        }));
        let mut basefield: std__Ios_Fmtflags = {
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let is_mark: Value<FnPtr<fn(i8) -> bool>> = Rc::new(RefCell::new(lambda!(
            {
                let has_groups: Ptr<bool> = has_groups.as_pointer();
                let separator: Ptr<i8> = separator.as_pointer();
                let point: Ptr<i8> = point.as_pointer();
            },
            |mut c: i8| -> bool {
                return ((has_groups.read()) && ((c as i32) == ((separator.read()) as i32)))
                    || ((c as i32) == ((point.read()) as i32));
            }
        )));
        let mut negative: bool = false;
        if {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            let mut c: i8 = {
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            };
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (!({ (*is_mark.borrow()).call(c) }))
            {
                negative = (c as i32) == ((('-' as i8) as i8) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) && ((({
            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(LvalueRef::bind(
                in_.as_pointer(),
            ))
        }) as i32)
            == ((('0' as i8) as i8) as i32))
            && (base != 10)
            && (!({
                (*is_mark.borrow()).call({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                })
            }))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_102(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
                && (!({
                    (*is_mark.borrow()).call({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    })
                }))
                && (((({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                }) as i32)
                    == ((('x' as i8) as i8) as i32))
                    || ((({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    }) as i32)
                        == ((('X' as i8) as i8) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if base == 0 {
                base = 8;
            } else if base == 16 {
                group = 1;
            }
        }
        if base == 0 {
            base = 10;
        }
        let mut is_signed: bool = true;
        let mut max: u64 = (<i64>::MAX) as u64;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| CxxVector::construct(
            groups.clone(),
            ()
        ));
        'loop_: while {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            'for_body: {
                let mut c: i8 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                };
                if (*has_groups.borrow()) && ((c as i32) == ((*separator.borrow()) as i32)) {
                    if group == 0 {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == ((*point.borrow()) as i32) {
                    break 'loop_;
                }
                let mut digit: i32 = {
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                };
                if digit >= base {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if number > ((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
            if !({
                __cpp2rust_check_groups_126(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write(4 as std__Ios_Iostate);
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_i64);
            state.write(4 as std__Ios_Iostate);
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <i64>::MIN
            } else {
                <i64>::MAX
            };
            value.write(__rhs);
            state.write(4 as std__Ios_Iostate);
        } else {
            value.write(if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            } as i64);
        }
        if {
            operator_eq_101(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            operator_bitor_assign_57(LvalueRef::bind((state).clone()), 2 as std__Ios_Iostate);
        }
        return (*in_.borrow()).clone();
    }
    fn __get_integer_26_unsigned_short(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u16>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let end: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(end));
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, Vec<i8>, |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let has_groups: Value<bool> = Rc::new(RefCell::new({
            __cpp2rust_has_groups_121(LvalueRef::bind(grouping.as_pointer()))
        }));
        let separator: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone()))
        }));
        let point: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone()))
        }));
        let mut basefield: std__Ios_Fmtflags = {
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let is_mark: Value<FnPtr<fn(i8) -> bool>> = Rc::new(RefCell::new(lambda!(
            {
                let has_groups: Ptr<bool> = has_groups.as_pointer();
                let separator: Ptr<i8> = separator.as_pointer();
                let point: Ptr<i8> = point.as_pointer();
            },
            |mut c: i8| -> bool {
                return ((has_groups.read()) && ((c as i32) == ((separator.read()) as i32)))
                    || ((c as i32) == ((point.read()) as i32));
            }
        )));
        let mut negative: bool = false;
        if {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            let mut c: i8 = {
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            };
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (!({ (*is_mark.borrow()).call(c) }))
            {
                negative = (c as i32) == ((('-' as i8) as i8) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) && ((({
            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(LvalueRef::bind(
                in_.as_pointer(),
            ))
        }) as i32)
            == ((('0' as i8) as i8) as i32))
            && (base != 10)
            && (!({
                (*is_mark.borrow()).call({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                })
            }))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_102(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
                && (!({
                    (*is_mark.borrow()).call({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    })
                }))
                && (((({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                }) as i32)
                    == ((('x' as i8) as i8) as i32))
                    || ((({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    }) as i32)
                        == ((('X' as i8) as i8) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if base == 0 {
                base = 8;
            } else if base == 16 {
                group = 1;
            }
        }
        if base == 0 {
            base = 10;
        }
        let mut is_signed: bool = false;
        let mut max: u64 = (<u16>::MAX) as u64;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| CxxVector::construct(
            groups.clone(),
            ()
        ));
        'loop_: while {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            'for_body: {
                let mut c: i8 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                };
                if (*has_groups.borrow()) && ((c as i32) == ((*separator.borrow()) as i32)) {
                    if group == 0 {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == ((*point.borrow()) as i32) {
                    break 'loop_;
                }
                let mut digit: i32 = {
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                };
                if digit >= base {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if number > ((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
            if !({
                __cpp2rust_check_groups_126(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write(4 as std__Ios_Iostate);
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_u16);
            state.write(4 as std__Ios_Iostate);
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <u16>::MIN
            } else {
                <u16>::MAX
            };
            value.write(__rhs);
            state.write(4 as std__Ios_Iostate);
        } else {
            value.write(if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            } as u16);
        }
        if {
            operator_eq_101(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            operator_bitor_assign_57(LvalueRef::bind((state).clone()), 2 as std__Ios_Iostate);
        }
        return (*in_.borrow()).clone();
    }
    fn __get_integer_26_unsigned_int(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let end: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(end));
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, Vec<i8>, |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let has_groups: Value<bool> = Rc::new(RefCell::new({
            __cpp2rust_has_groups_121(LvalueRef::bind(grouping.as_pointer()))
        }));
        let separator: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone()))
        }));
        let point: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone()))
        }));
        let mut basefield: std__Ios_Fmtflags = {
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let is_mark: Value<FnPtr<fn(i8) -> bool>> = Rc::new(RefCell::new(lambda!(
            {
                let has_groups: Ptr<bool> = has_groups.as_pointer();
                let separator: Ptr<i8> = separator.as_pointer();
                let point: Ptr<i8> = point.as_pointer();
            },
            |mut c: i8| -> bool {
                return ((has_groups.read()) && ((c as i32) == ((separator.read()) as i32)))
                    || ((c as i32) == ((point.read()) as i32));
            }
        )));
        let mut negative: bool = false;
        if {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            let mut c: i8 = {
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            };
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (!({ (*is_mark.borrow()).call(c) }))
            {
                negative = (c as i32) == ((('-' as i8) as i8) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) && ((({
            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(LvalueRef::bind(
                in_.as_pointer(),
            ))
        }) as i32)
            == ((('0' as i8) as i8) as i32))
            && (base != 10)
            && (!({
                (*is_mark.borrow()).call({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                })
            }))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_102(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
                && (!({
                    (*is_mark.borrow()).call({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    })
                }))
                && (((({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                }) as i32)
                    == ((('x' as i8) as i8) as i32))
                    || ((({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    }) as i32)
                        == ((('X' as i8) as i8) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if base == 0 {
                base = 8;
            } else if base == 16 {
                group = 1;
            }
        }
        if base == 0 {
            base = 10;
        }
        let mut is_signed: bool = false;
        let mut max: u64 = (<u32>::MAX) as u64;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| CxxVector::construct(
            groups.clone(),
            ()
        ));
        'loop_: while {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            'for_body: {
                let mut c: i8 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                };
                if (*has_groups.borrow()) && ((c as i32) == ((*separator.borrow()) as i32)) {
                    if group == 0 {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == ((*point.borrow()) as i32) {
                    break 'loop_;
                }
                let mut digit: i32 = {
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                };
                if digit >= base {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if number > ((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
            if !({
                __cpp2rust_check_groups_126(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write(4 as std__Ios_Iostate);
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_u32);
            state.write(4 as std__Ios_Iostate);
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <u32>::MIN
            } else {
                <u32>::MAX
            };
            value.write(__rhs);
            state.write(4 as std__Ios_Iostate);
        } else {
            value.write(if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            } as u32);
        }
        if {
            operator_eq_101(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            operator_bitor_assign_57(LvalueRef::bind((state).clone()), 2 as std__Ios_Iostate);
        }
        return (*in_.borrow()).clone();
    }
    fn __get_integer_26_unsigned_long(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let end: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(end));
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, Vec<i8>, |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let has_groups: Value<bool> = Rc::new(RefCell::new({
            __cpp2rust_has_groups_121(LvalueRef::bind(grouping.as_pointer()))
        }));
        let separator: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone()))
        }));
        let point: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone()))
        }));
        let mut basefield: std__Ios_Fmtflags = {
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let is_mark: Value<FnPtr<fn(i8) -> bool>> = Rc::new(RefCell::new(lambda!(
            {
                let has_groups: Ptr<bool> = has_groups.as_pointer();
                let separator: Ptr<i8> = separator.as_pointer();
                let point: Ptr<i8> = point.as_pointer();
            },
            |mut c: i8| -> bool {
                return ((has_groups.read()) && ((c as i32) == ((separator.read()) as i32)))
                    || ((c as i32) == ((point.read()) as i32));
            }
        )));
        let mut negative: bool = false;
        if {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            let mut c: i8 = {
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            };
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (!({ (*is_mark.borrow()).call(c) }))
            {
                negative = (c as i32) == ((('-' as i8) as i8) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) && ((({
            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(LvalueRef::bind(
                in_.as_pointer(),
            ))
        }) as i32)
            == ((('0' as i8) as i8) as i32))
            && (base != 10)
            && (!({
                (*is_mark.borrow()).call({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                })
            }))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_102(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
                && (!({
                    (*is_mark.borrow()).call({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    })
                }))
                && (((({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                }) as i32)
                    == ((('x' as i8) as i8) as i32))
                    || ((({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    }) as i32)
                        == ((('X' as i8) as i8) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if base == 0 {
                base = 8;
            } else if base == 16 {
                group = 1;
            }
        }
        if base == 0 {
            base = 10;
        }
        let mut is_signed: bool = false;
        let mut max: u64 = (<u64>::MAX) as u64;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| CxxVector::construct(
            groups.clone(),
            ()
        ));
        'loop_: while {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            'for_body: {
                let mut c: i8 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                };
                if (*has_groups.borrow()) && ((c as i32) == ((*separator.borrow()) as i32)) {
                    if group == 0 {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == ((*point.borrow()) as i32) {
                    break 'loop_;
                }
                let mut digit: i32 = {
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                };
                if digit >= base {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if number > ((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
            if !({
                __cpp2rust_check_groups_126(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write(4 as std__Ios_Iostate);
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_u64);
            state.write(4 as std__Ios_Iostate);
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <u64>::MIN
            } else {
                <u64>::MAX
            };
            value.write(__rhs);
            state.write(4 as std__Ios_Iostate);
        } else {
            value.write(if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            });
        }
        if {
            operator_eq_101(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            operator_bitor_assign_57(LvalueRef::bind((state).clone()), 2 as std__Ios_Iostate);
        }
        return (*in_.borrow()).clone();
    }
    fn __get_integer_26_unsigned_long_long(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<u64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let end: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(end));
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, Vec<i8>, |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let has_groups: Value<bool> = Rc::new(RefCell::new({
            __cpp2rust_has_groups_121(LvalueRef::bind(grouping.as_pointer()))
        }));
        let separator: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone()))
        }));
        let point: Value<i8> = Rc::new(RefCell::new({
            std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone()))
        }));
        let mut basefield: std__Ios_Fmtflags = {
            operator_bitand_45(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        let mut base: i32 = if (basefield as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (basefield as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                if (basefield as i32) == (((0) as std__Ios_Fmtflags) as i32) {
                    0
                } else {
                    10
                }
            }
        };
        let is_mark: Value<FnPtr<fn(i8) -> bool>> = Rc::new(RefCell::new(lambda!(
            {
                let has_groups: Ptr<bool> = has_groups.as_pointer();
                let separator: Ptr<i8> = separator.as_pointer();
                let point: Ptr<i8> = point.as_pointer();
            },
            |mut c: i8| -> bool {
                return ((has_groups.read()) && ((c as i32) == ((separator.read()) as i32)))
                    || ((c as i32) == ((point.read()) as i32));
            }
        )));
        let mut negative: bool = false;
        if {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            let mut c: i8 = {
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            };
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (!({ (*is_mark.borrow()).call(c) }))
            {
                negative = (c as i32) == ((('-' as i8) as i8) as i32);
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) && ((({
            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(LvalueRef::bind(
                in_.as_pointer(),
            ))
        }) as i32)
            == ((('0' as i8) as i8) as i32))
            && (base != 10)
            && (!({
                (*is_mark.borrow()).call({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                })
            }))
        {
            any = true;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_102(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
                && (!({
                    (*is_mark.borrow()).call({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    })
                }))
                && (((({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                }) as i32)
                    == ((('x' as i8) as i8) as i32))
                    || ((({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(in_.as_pointer()),
                        )
                    }) as i32)
                        == ((('X' as i8) as i8) as i32)))
            {
                any = false;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if base == 0 {
                base = 8;
            } else if base == 16 {
                group = 1;
            }
        }
        if base == 0 {
            base = 10;
        }
        let mut is_signed: bool = false;
        let mut max: u64 = <u64>::MAX;
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, CxxVector<i32>, |groups| CxxVector::construct(
            groups.clone(),
            ()
        ));
        'loop_: while {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            'for_body: {
                let mut c: i8 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                };
                if (*has_groups.borrow()) && ((c as i32) == ((*separator.borrow()) as i32)) {
                    if group == 0 {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    group = 0;
                    break 'for_body;
                }
                if (c as i32) == ((*point.borrow()) as i32) {
                    break 'loop_;
                }
                let mut digit: i32 = {
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                };
                if digit >= base {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if number > ((limit).wrapping_sub(digit as u64)).wrapping_div(base as u64) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul(base as u64)).wrapping_add(digit as u64);
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
            if !({
                __cpp2rust_check_groups_126(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write(4 as std__Ios_Iostate);
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_u64);
            state.write(4 as std__Ios_Iostate);
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <u64>::MIN
            } else {
                <u64>::MAX
            };
            value.write(__rhs);
            state.write(4 as std__Ios_Iostate);
        } else {
            value.write(if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            } as u64);
        }
        if {
            operator_eq_101(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            operator_bitor_assign_57(LvalueRef::bind((state).clone()), 2 as std__Ios_Iostate);
        }
        return (*in_.borrow()).clone();
    }
    fn __get_float_30_float(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f32>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let end: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(end));
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, Vec<i8>, |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut has_groups: bool =
            { __cpp2rust_has_groups_121(LvalueRef::bind(grouping.as_pointer())) };
        let mut separator: i8 =
            { std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) };
        let mut point: i8 = { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        object!(groups, CxxVector<i32>, |groups| CxxVector::construct(
            groups.clone(),
            ()
        ));
        let mut group: i32 = 0;
        let mut has_digits: bool = false;
        let mut has_point: bool = false;
        let mut has_exponent: bool = false;
        let mut valid: bool = true;
        'loop_: while {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            'for_body: {
                let mut c: i8 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                };
                let mut digit: i32 = {
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                };
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if group == 0 {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    group = 0;
                } else if (c as i32) == (point as i32) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if !((*groups.borrow()).empty()) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    }
                    {
                        (*text.borrow_mut()).append_chars(&['.' as i8]);
                    };
                    has_point = true;
                } else if digit < 10 {
                    {
                        (*text.borrow_mut()).append_chars(&[((('0' as i8) as i32) + digit) as i8]);
                    };
                    has_digits = true;
                    group.prefix_inc();
                } else if (digit == 14) && (has_digits) && (!(has_exponent)) {
                    if (!((*groups.borrow()).empty())) && (!(has_point)) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    }
                    {
                        (*text.borrow_mut()).append_chars(&['e' as i8]);
                    };
                    has_exponent = true;
                } else if (((c as i32) == ((('+' as i8) as i8) as i32))
                    || ((c as i32) == ((('-' as i8) as i8) as i32)))
                    && (((*text.borrow()).len() <= 1)
                        || ((({
                            let __n = (*text.borrow()).len() - 2;
                            text.decay().offset((__n) as isize)
                        }
                        .read()) as i32)
                            == (('e' as i8) as i32)))
                {
                    {
                        let mut __tmp_90 = {
                            if (c as i32) == ((('-' as i8) as i8) as i32) {
                                '-' as i8
                            } else {
                                '+' as i8
                            }
                        };
                        (*text.borrow_mut()).append_chars(&[__tmp_90]);
                    };
                } else {
                    break 'loop_;
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if (!((*groups.borrow()).empty())) && (!(has_point)) && (!(has_exponent)) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
        }
        value.write(0_f32);
        if (valid) && (has_digits) {
            object!(guard, std___cpp2rust_c_locale, |guard| {
                temporary!(__tmp_91: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std___cpp2rust_c_locale::constructor_1(
                    guard.clone(),
                    1,
                    LvalueRef::bind(temporary!(
                        __tmp_91 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            });
            let rest: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
            {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__parse_27(
                    text.decay(),
                    rest.as_pointer(),
                    LvalueRef::bind((value).clone()),
                )
            };
            if (((*rest.borrow()).read()) as i32) != (('\0' as i8) as i32) {
                value.write(0_f32);
                state.write(4 as std__Ios_Iostate);
            } else if ({ value.read() } > { <f32>::MAX }) {
                let __rhs = <f32>::MAX;
                value.write(__rhs);
                state.write(4 as std__Ios_Iostate);
            } else if { value.read() } < { -3.4028235e+38_f32 as f32 } {
                let __rhs = -3.4028235e+38_f32 as f32;
                value.write(__rhs);
                state.write(4 as std__Ios_Iostate);
            }
            if (!((*groups.borrow()).empty()))
                && (!({
                    __cpp2rust_check_groups_126(
                        LvalueRef::bind(groups.as_pointer()),
                        LvalueRef::bind(grouping.as_pointer()),
                    )
                }))
            {
                state.write(4 as std__Ios_Iostate);
            }
        } else {
            state.write(4 as std__Ios_Iostate);
        }
        if {
            operator_eq_101(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            operator_bitor_assign_57(LvalueRef::bind((state).clone()), 2 as std__Ios_Iostate);
        }
        return (*in_.borrow()).clone();
    }
    fn __get_float_30_double(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let end: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(end));
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, Vec<i8>, |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut has_groups: bool =
            { __cpp2rust_has_groups_121(LvalueRef::bind(grouping.as_pointer())) };
        let mut separator: i8 =
            { std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) };
        let mut point: i8 = { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        object!(groups, CxxVector<i32>, |groups| CxxVector::construct(
            groups.clone(),
            ()
        ));
        let mut group: i32 = 0;
        let mut has_digits: bool = false;
        let mut has_point: bool = false;
        let mut has_exponent: bool = false;
        let mut valid: bool = true;
        'loop_: while {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            'for_body: {
                let mut c: i8 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                };
                let mut digit: i32 = {
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                };
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if group == 0 {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    group = 0;
                } else if (c as i32) == (point as i32) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if !((*groups.borrow()).empty()) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    }
                    {
                        (*text.borrow_mut()).append_chars(&['.' as i8]);
                    };
                    has_point = true;
                } else if digit < 10 {
                    {
                        (*text.borrow_mut()).append_chars(&[((('0' as i8) as i32) + digit) as i8]);
                    };
                    has_digits = true;
                    group.prefix_inc();
                } else if (digit == 14) && (has_digits) && (!(has_exponent)) {
                    if (!((*groups.borrow()).empty())) && (!(has_point)) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    }
                    {
                        (*text.borrow_mut()).append_chars(&['e' as i8]);
                    };
                    has_exponent = true;
                } else if (((c as i32) == ((('+' as i8) as i8) as i32))
                    || ((c as i32) == ((('-' as i8) as i8) as i32)))
                    && (((*text.borrow()).len() <= 1)
                        || ((({
                            let __n = (*text.borrow()).len() - 2;
                            text.decay().offset((__n) as isize)
                        }
                        .read()) as i32)
                            == (('e' as i8) as i32)))
                {
                    {
                        let mut __tmp_92 = {
                            if (c as i32) == ((('-' as i8) as i8) as i32) {
                                '-' as i8
                            } else {
                                '+' as i8
                            }
                        };
                        (*text.borrow_mut()).append_chars(&[__tmp_92]);
                    };
                } else {
                    break 'loop_;
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if (!((*groups.borrow()).empty())) && (!(has_point)) && (!(has_exponent)) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
        }
        value.write(0_f64);
        if (valid) && (has_digits) {
            object!(guard, std___cpp2rust_c_locale, |guard| {
                temporary!(__tmp_93: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std___cpp2rust_c_locale::constructor_1(
                    guard.clone(),
                    1,
                    LvalueRef::bind(temporary!(
                        __tmp_93 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            });
            let rest: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
            {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__parse_28(
                    text.decay(),
                    rest.as_pointer(),
                    LvalueRef::bind((value).clone()),
                )
            };
            if (((*rest.borrow()).read()) as i32) != (('\0' as i8) as i32) {
                value.write(0_f64);
                state.write(4 as std__Ios_Iostate);
            } else if ({ value.read() } > { <f64>::MAX }) {
                let __rhs = <f64>::MAX;
                value.write(__rhs);
                state.write(4 as std__Ios_Iostate);
            } else if { value.read() } < { -1.7976931348623157e+308_f64 as f64 } {
                let __rhs = -1.7976931348623157e+308_f64 as f64;
                value.write(__rhs);
                state.write(4 as std__Ios_Iostate);
            }
            if (!((*groups.borrow()).empty()))
                && (!({
                    __cpp2rust_check_groups_126(
                        LvalueRef::bind(groups.as_pointer()),
                        LvalueRef::bind(grouping.as_pointer()),
                    )
                }))
            {
                state.write(4 as std__Ios_Iostate);
            }
        } else {
            state.write(4 as std__Ios_Iostate);
        }
        if {
            operator_eq_101(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            operator_bitor_assign_57(LvalueRef::bind((state).clone()), 2 as std__Ios_Iostate);
        }
        return (*in_.borrow()).clone();
    }
    fn __get_float_30_long_double(
        this: LvalueRef<Const<Self>>,
        in_: std_istreambuf_iterator_char__std_char_traits_char__,
        end: std_istreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        state: LvalueRef<std__Ios_Iostate>,
        value: LvalueRef<f64>,
    ) -> std_istreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let state = state.as_pointer();
        let value = value.as_pointer();
        let in_: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(in_));
        let end: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
            Rc::new(RefCell::new(end));
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_36(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, Vec<i8>, |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut has_groups: bool =
            { __cpp2rust_has_groups_121(LvalueRef::bind(grouping.as_pointer())) };
        let mut separator: i8 =
            { std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) };
        let mut point: i8 = { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) };
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        object!(groups, CxxVector<i32>, |groups| CxxVector::construct(
            groups.clone(),
            ()
        ));
        let mut group: i32 = 0;
        let mut has_digits: bool = false;
        let mut has_point: bool = false;
        let mut has_exponent: bool = false;
        let mut valid: bool = true;
        'loop_: while {
            operator_ne_102(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            'for_body: {
                let mut c: i8 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                };
                let mut digit: i32 = {
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                };
                if (has_groups) && ((c as i32) == (separator as i32)) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if group == 0 {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    group = 0;
                } else if (c as i32) == (point as i32) {
                    if (has_point) || (has_exponent) {
                        break 'loop_;
                    }
                    if !((*groups.borrow()).empty()) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    }
                    {
                        (*text.borrow_mut()).append_chars(&['.' as i8]);
                    };
                    has_point = true;
                } else if digit < 10 {
                    {
                        (*text.borrow_mut()).append_chars(&[((('0' as i8) as i32) + digit) as i8]);
                    };
                    has_digits = true;
                    group.prefix_inc();
                } else if (digit == 14) && (has_digits) && (!(has_exponent)) {
                    if (!((*groups.borrow()).empty())) && (!(has_point)) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
                    }
                    {
                        (*text.borrow_mut()).append_chars(&['e' as i8]);
                    };
                    has_exponent = true;
                } else if (((c as i32) == ((('+' as i8) as i8) as i32))
                    || ((c as i32) == ((('-' as i8) as i8) as i32)))
                    && (((*text.borrow()).len() <= 1)
                        || ((({
                            let __n = (*text.borrow()).len() - 2;
                            text.decay().offset((__n) as isize)
                        }
                        .read()) as i32)
                            == (('e' as i8) as i32)))
                {
                    {
                        let mut __tmp_94 = {
                            if (c as i32) == ((('-' as i8) as i8) as i32) {
                                '-' as i8
                            } else {
                                '+' as i8
                            }
                        };
                        (*text.borrow_mut()).append_chars(&[__tmp_94]);
                    };
                } else {
                    break 'loop_;
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if (!((*groups.borrow()).empty())) && (!(has_point)) && (!(has_exponent)) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), group);
        }
        value.write(0_f64);
        if (valid) && (has_digits) {
            object!(guard, std___cpp2rust_c_locale, |guard| {
                temporary!(__tmp_95: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std___cpp2rust_c_locale::constructor_1(
                    guard.clone(),
                    1,
                    LvalueRef::bind(temporary!(
                        __tmp_95 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            });
            let rest: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
            {
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__parse_29(
                    text.decay(),
                    rest.as_pointer(),
                    LvalueRef::bind((value).clone()),
                )
            };
            if (((*rest.borrow()).read()) as i32) != (('\0' as i8) as i32) {
                value.write(0_f64);
                state.write(4 as std__Ios_Iostate);
            } else if ({ value.read() } > { <f64>::MAX }) {
                let __rhs = <f64>::MAX;
                value.write(__rhs);
                state.write(4 as std__Ios_Iostate);
            } else if { value.read() } < { f64::NEG_INFINITY as f64 } {
                let __rhs = f64::NEG_INFINITY as f64;
                value.write(__rhs);
                state.write(4 as std__Ios_Iostate);
            }
            if (!((*groups.borrow()).empty()))
                && (!({
                    __cpp2rust_check_groups_126(
                        LvalueRef::bind(groups.as_pointer()),
                        LvalueRef::bind(grouping.as_pointer()),
                    )
                }))
            {
                state.write(4 as std__Ios_Iostate);
            }
        } else {
            state.write(4 as std__Ios_Iostate);
        }
        if {
            operator_eq_101(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        } {
            operator_bitor_assign_57(LvalueRef::bind((state).clone()), 2 as std__Ios_Iostate);
        }
        return (*in_.borrow()).clone();
    }
}
impl Destructible for std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        field!(this, __vptr).write(VPtr::new(
            &std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
thread_local!(
    static table_116: Value<std___cpp2rust_ctype_table> = Rc::new(RefCell::new({
        let __v: Value<std___cpp2rust_ctype_table> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_ctype_table::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(88)]
pub struct std_basic_ios_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_ios_base,
    #[offset(64)]
    #[byte_size(8)]
    buffer_: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    #[offset(72)]
    #[byte_size(8)]
    tie_: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    #[offset(80)]
    fill_: i8,
    #[offset(81)]
    has_fill_: bool,
}
impl std_basic_ios_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_char__std_char_traits_char__>(
            c"St9basic_iosIcSt11char_traitsIcEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_ios_char__std_char_traits_char__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({
            std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind(this.clone()))
        });
    }
    pub fn rdstate(this: LvalueRef<Const<Self>>) -> std__Ios_Iostate {
        let this = this.const_cast();
        return field!(field!(this, __base), state_).read();
    }
    pub fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        let __rhs = if !((field!(this, buffer_).cloned()).is_null()) {
            state
        } else {
            { operator_bitor_55(state, 1 as std__Ios_Iostate) }
        };
        field!(field!(this, __base), state_).write(__rhs);
        if (({
            operator_bitand_54(
                field!(field!(this, __base), exceptions_).read(),
                field!(field!(this, __base), state_).read(),
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_96: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_ios_base_failure as ZeroInitialization>::zero_init());
                        std_ios_base_failure::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"basic_ios::clear"),
                            LvalueRef::bind(temporary!(
                                __tmp_96 = Rc::new(RefCell::new({
                                    make_error_code_40(std_io_errc_stream)
                                }))
                            )),
                        );
                        __p
                    },
                    "failure",
                    [
                        ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                        ("St12system_error", |__p| {
                            Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                        }),
                        ("St13runtime_error", |__p| {
                            Box::new(
                                (__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }),
                            )
                        }),
                        ("St9exception", |__p| {
                            Box::new((__p).map_non_null(|__p| {
                                field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                            }))
                        }),
                    ],
                )
            };
        }
    }
    pub fn setstate(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::clear(LvalueRef::bind(this.clone()), {
                operator_bitor_55(field!(field!(this, __base), state_).read(), state)
            })
        };
    }
    pub fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == ((0 as std__Ios_Iostate) as i32);
    }
    pub fn eof(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_54(
                field!(field!(this, __base), state_).read(),
                2 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub fn fail(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_54(field!(field!(this, __base), state_).read(), {
                operator_bitor_55(1 as std__Ios_Iostate, 4 as std__Ios_Iostate)
            })
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_54(
                field!(field!(this, __base), state_).read(),
                1 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub fn tie_14(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.const_cast();
        return field!(this, tie_).cloned();
    }
    pub fn tie_15(
        this: LvalueRef<Self>,
        mut stream: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let mut old: Ptr<std_basic_ostream_char__std_char_traits_char__> =
            field!(this, tie_).cloned();
        field!(this, tie_).write((stream).clone());
        return old;
    }
    pub fn rdbuf_16(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.const_cast();
        return field!(this, buffer_).cloned();
    }
    pub fn rdbuf_17(
        this: LvalueRef<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let mut old: Ptr<std_basic_streambuf_char__std_char_traits_char__> =
            field!(this, buffer_).cloned();
        field!(this, buffer_).write((buffer).clone());
        {
            std_basic_ios_char__std_char_traits_char__::clear(
                LvalueRef::bind(this.clone()),
                0 as std__Ios_Iostate,
            )
        };
        return old;
    }
    pub fn fill_19(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return if field!(this, has_fill_).read() {
            field!(this, fill_).read()
        } else {
            {
                std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(this.clone()),
                    ' ' as i8,
                )
            }
        };
    }
    pub fn widen(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return {
            std_ctype_char_::widen_10(
                LvalueRef::bind(
                    ({
                        use_facet_34(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            locale_
                        )))
                    })
                    .const_cast(),
                ),
                c,
            )
        };
    }
    pub fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        operator_bitor_assign_57(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            1 as std__Ios_Iostate,
        );
        if (({
            operator_bitand_54(
                field!(field!(this, __base), exceptions_).read(),
                1 as std__Ios_Iostate,
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            ::libcc2rs::rethrow();
        }
    }
    pub fn __set_state(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        operator_bitor_assign_57(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            state,
        );
    }
    fn constructor_2(this: Ptr<Self>) {
        std_ios_base::constructor_2(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, buffer_)
            .write(Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null());
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__std_char_traits_char__>::null());
        field!(this, fill_).write(0_i8);
        field!(this, has_fill_).write(false);
    }
    fn init(
        this: LvalueRef<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let __rhs = { operator_bitor_46(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) };
        field!(field!(this, __base), flags_).write(__rhs);
        field!(field!(this, __base), precision_).write(6_isize);
        field!(field!(this, __base), width_).write(0_isize);
        field!(field!(this, __base), exceptions_).write(0 as std__Ios_Iostate);
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__std_char_traits_char__>::null());
        field!(this, has_fill_).write(false);
        field!(this, buffer_).write((buffer).clone());
        field!(field!(this, __base), state_).write(if !((buffer).is_null()) {
            goodbit_81.with(|rc| *rc.borrow())
        } else {
            badbit_78.with(|rc| *rc.borrow())
        });
    }
    fn swap(this: LvalueRef<Self>, other: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_ios_base::__swap_format(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind(field_ptr!(other, __base)),
            )
        };
        swap(
            (field_ptr!(this, tie_)).bind_lvalue(),
            (field_ptr!(other, tie_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, fill_)).bind_lvalue(),
            (field_ptr!(other, fill_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, has_fill_)).bind_lvalue(),
            (field_ptr!(other, has_fill_)).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_ios_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(16)]
pub struct std_basic_ostream_char__sentry {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    #[offset(8)]
    ok_: bool,
}
impl std_basic_ostream_char__sentry {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, ok_).write(false);
        if (!(({
            std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        })
        .is_null()))
            && ({
                std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                    field!(stream, __vbase_ptr).cloned(),
                ))
            })
        {
            {
                std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind({
                    std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                        field!(stream, __vbase_ptr).cloned(),
                    ))
                }))
            };
        }
        if {
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            field!(this, ok_).write(true);
        } else if {
            std_basic_ios_char__std_char_traits_char__::bad(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(stream, __vbase_ptr).cloned()),
                    4 as std__Ios_Iostate,
                )
            };
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, ok_).read();
    }
}
impl Destructible for std_basic_ostream_char__sentry {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((({
            operator_bitand_45(
                {
                    std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                        field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                        __base
                    )))
                },
                8192 as std__Ios_Fmtflags,
            )
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32))
            && (!(libcc2rs::uncaught_exceptions() > 0))
            && ({
                std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                    field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                ))
            })
            && (!(({
                std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                ))
            })
            .is_null()))
            && (({
                std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind({
                    std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                        field!(field!(this, stream_).cloned(), __vbase_ptr).cloned(),
                    ))
                }))
            }) == -1_i32)
        {
            {
                std_basic_ios_char__std_char_traits_char__::__set_state(
                    LvalueRef::bind(field!(field!(this, stream_).cloned(), __vbase_ptr).cloned()),
                    1 as std__Ios_Iostate,
                )
            };
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(128)]
pub struct std_basic_ostream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
}
impl std_basic_ostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostream_char__std_char_traits_char__>(c"So"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_ostream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ostream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (buffer).clone(),
            )
        };
    }
    pub fn operator_shl_3(
        this: LvalueRef<Self>,
        mut manipulator: FnPtr<
            fn(
                LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
            ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
        >,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({ manipulator.call(LvalueRef::bind((this).clone())) }).as_pointer(),
        );
    }
    pub fn operator_shl_5(
        this: LvalueRef<Self>,
        mut manipulator: FnPtr<fn(LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base>>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        {
            manipulator.call(LvalueRef::bind(field_ptr!(
                field!(this, __vbase_ptr).cloned(),
                __base
            )))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_shl_6(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::__insert_37__Bool(
                    LvalueRef::bind(this.clone()),
                    value,
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_shl_9(
        this: LvalueRef<Self>,
        mut value: i32,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            if {
                std_basic_ostream_char__std_char_traits_char__::__is_decimal(LvalueRef::bind(
                    this.clone(),
                ))
            } {
                ({
                    std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                        LvalueRef::bind(this.clone()),
                        value as i64,
                    )
                })
                .as_pointer()
            } else {
                ({
                    std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                        LvalueRef::bind(this.clone()),
                        (value as u32) as i64,
                    )
                })
                .as_pointer()
            },
        );
    }
    pub fn operator_shl_11(
        this: LvalueRef<Self>,
        mut value: i64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                    LvalueRef::bind(this.clone()),
                    value,
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_shl_12(
        this: LvalueRef<Self>,
        mut value: u64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::__insert_37_unsigned_long(
                    LvalueRef::bind(this.clone()),
                    value,
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_shl_16(
        this: LvalueRef<Self>,
        mut value: f64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::__insert_37_double(
                    LvalueRef::bind(this.clone()),
                    value,
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_shl_20(
        this: LvalueRef<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if ({ std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) })
            && (!((buffer).is_null()))
        {
            let mut any: bool = false;
            match ::libcc2rs::catch::<()>(&["..."], || {
                let c: Value<i32> = Rc::new(RefCell::new({
                    std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                        (buffer).clone(),
                    ))
                }));
                'loop_: while {
                    temporary!(__tmp_97: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_98: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_99: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    (!({
                        temporary!(
                            __tmp_97 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32))
                        );
                        char_traits_eq_int_type_97(
                            LvalueRef::bind(c.as_pointer()),
                            LvalueRef::bind(__tmp_97.as_pointer()),
                        )
                    })) && (!({
                        temporary!(
                            __tmp_98 = Rc::new(RefCell::new({
                                std_basic_streambuf_char__std_char_traits_char__::sputc(
                                    LvalueRef::bind({
                                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                        )
                                    }),
                                    ({
                                        char_traits_to_char_type_100(LvalueRef::bind(
                                            c.as_pointer(),
                                        ))
                                    }) as i8,
                                )
                            }))
                        );
                        temporary!(
                            __tmp_99 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32))
                        );
                        char_traits_eq_int_type_97(
                            LvalueRef::bind(__tmp_98.as_pointer()),
                            LvalueRef::bind(__tmp_99.as_pointer()),
                        )
                    }))
                } {
                    any = true;
                    let __rhs = {
                        std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind(
                            (buffer).clone(),
                        ))
                    };
                    (*c.borrow_mut()) = __rhs;
                }
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if !(any) {
                state = 4 as std__Ios_Iostate;
            }
        } else if (buffer).is_null() {
            state = 1 as std__Ios_Iostate;
        }
        if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                    state,
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn put(
        this: LvalueRef<Self>,
        mut c: i8,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || {
                if {
                    temporary!(__tmp_100: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_101: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_100 = Rc::new(RefCell::new({
                                std_basic_streambuf_char__std_char_traits_char__::sputc(
                                    LvalueRef::bind({
                                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                        )
                                    }),
                                    c,
                                )
                            }))
                        );
                        temporary!(
                            __tmp_101 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32))
                        );
                        char_traits_eq_int_type_97(
                            LvalueRef::bind(__tmp_100.as_pointer()),
                            LvalueRef::bind(__tmp_101.as_pointer()),
                        )
                    }
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        state,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn flush(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if !(({
            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                field!(this, __vbase_ptr).cloned(),
            ))
        })
        .is_null())
        {
            object!(
                ok,
                std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
            );
            if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
                let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
                match ::libcc2rs::catch::<()>(&["..."], || {
                    if ({
                        std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                            {
                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                )
                            },
                        ))
                    }) == -1_i32
                    {
                        state = 1 as std__Ios_Iostate;
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        {
                            std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        };
                    }
                    _ => unreachable!(),
                };
                if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                    {
                        std_basic_ios_char__std_char_traits_char__::setstate(
                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                            state,
                        )
                    };
                }
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn __put_text(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: isize,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut good: bool = true;
            match ::libcc2rs::catch::<()>(&["..."], || {
                let mut padding: isize = if ({
                    std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                        field!(this, __vbase_ptr).cloned(),
                        __base
                    )))
                }) > n
                {
                    ({
                        std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                            field!(this, __vbase_ptr).cloned(),
                            __base
                        )))
                    }) - n
                } else {
                    0_isize
                };
                let mut left: bool = (({
                    operator_bitand_45(
                        {
                            std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                field!(this, __vbase_ptr).cloned(),
                                __base
                            )))
                        },
                        176 as std__Ios_Fmtflags,
                    )
                }) as i32)
                    == ((32 as std__Ios_Fmtflags) as i32);
                good = ((left)
                    || ({
                        std_basic_ostream_char__std_char_traits_char__::__pad(
                            LvalueRef::bind(this.clone()),
                            padding,
                        )
                    }))
                    && ({
                        {
                            std_basic_streambuf_char__std_char_traits_char__::sputn(
                                LvalueRef::bind({
                                    std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                    )
                                }),
                                (chars).clone(),
                                n,
                            )
                        }
                    } == { n })
                    && ((!(left))
                        || ({
                            std_basic_ostream_char__std_char_traits_char__::__pad(
                                LvalueRef::bind(this.clone()),
                                padding,
                            )
                        }));
                {
                    std_ios_base::width_12(
                        LvalueRef::bind(field_ptr!(field!(this, __vbase_ptr).cloned(), __base)),
                        0_isize,
                    )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if !(good) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        1 as std__Ios_Iostate,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    fn constructor_2(this: Ptr<Self>) {
        Self::constructor_2_base(this, true)
    }
    fn constructor_2_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null(),
            )
        };
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::swap(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                LvalueRef::bind(field!(other, __vbase_ptr).cloned()),
            )
        };
    }
    fn __is_decimal(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        let mut base: std__Ios_Fmtflags = {
            operator_bitand_45(
                {
                    std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                        field!(this, __vbase_ptr).cloned(),
                        __base
                    )))
                },
                74 as std__Ios_Fmtflags,
            )
        };
        return ((base as i32) != ((64 as std__Ios_Fmtflags) as i32))
            && ((base as i32) != ((8 as std__Ios_Fmtflags) as i32));
    }
    fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_pointer();
        let mut fill: i8 = {
            std_basic_ios_char__std_char_traits_char__::fill_19(LvalueRef::bind(
                field!(this, __vbase_ptr).cloned(),
            ))
        };
        'loop_: while n > 0_isize {
            'for_body: {
                if {
                    temporary!(__tmp_102: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_103: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_102 = Rc::new(RefCell::new({
                                std_basic_streambuf_char__std_char_traits_char__::sputc(
                                    LvalueRef::bind({
                                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                            LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                        )
                                    }),
                                    fill,
                                )
                            }))
                        );
                        temporary!(
                            __tmp_103 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32))
                        );
                        char_traits_eq_int_type_97(
                            LvalueRef::bind(__tmp_102.as_pointer()),
                            LvalueRef::bind(__tmp_103.as_pointer()),
                        )
                    }
                } {
                    return false;
                }
            }
            n.prefix_dec();
        }
        return true;
    }
    fn __insert_37_long(
        this: LvalueRef<Self>,
        mut value: i64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        LvalueRef::bind((this).clone())
                    )
                );
                if {
                    temporary!(__tmp_104: Value<std_ostreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_ostreambuf_iterator_char__std_char_traits_char__::failed(
                            LvalueRef::bind(temporary!(
                                __tmp_104 = Rc::new(RefCell::new({
                                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_3 ( LvalueRef::bind((  { use_facet_35 ( LvalueRef ::bind ( (  { std_ios_base::_M_getloc ( LvalueRef::bind(field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) , ) }   ).const_cast() ) , ) }   ).const_cast() ) , { ( *out.borrow()  ).clone()  } , LvalueRef ::bind ( field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) ,   { std_basic_ios_char__std_char_traits_char__::fill_19 ( LvalueRef::bind(field!(this , __vbase_ptr).cloned() ) , ) }   , value , )
                                }))
                            )),
                        )
                    }
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        state,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    fn __insert_37_unsigned_long(
        this: LvalueRef<Self>,
        mut value: u64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        LvalueRef::bind((this).clone())
                    )
                );
                if {
                    temporary!(__tmp_105: Value<std_ostreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_ostreambuf_iterator_char__std_char_traits_char__::failed(
                            LvalueRef::bind(temporary!(
                                __tmp_105 = Rc::new(RefCell::new({
                                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_5 ( LvalueRef::bind((  { use_facet_35 ( LvalueRef ::bind ( (  { std_ios_base::_M_getloc ( LvalueRef::bind(field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) , ) }   ).const_cast() ) , ) }   ).const_cast() ) , { ( *out.borrow()  ).clone()  } , LvalueRef ::bind ( field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) ,   { std_basic_ios_char__std_char_traits_char__::fill_19 ( LvalueRef::bind(field!(this , __vbase_ptr).cloned() ) , ) }   , value , )
                                }))
                            )),
                        )
                    }
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        state,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    fn __insert_37__Bool(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        LvalueRef::bind((this).clone())
                    )
                );
                if {
                    temporary!(__tmp_106: Value<std_ostreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_ostreambuf_iterator_char__std_char_traits_char__::failed(
                            LvalueRef::bind(temporary!(
                                __tmp_106 = Rc::new(RefCell::new({
                                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_2 ( LvalueRef::bind((  { use_facet_35 ( LvalueRef ::bind ( (  { std_ios_base::_M_getloc ( LvalueRef::bind(field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) , ) }   ).const_cast() ) , ) }   ).const_cast() ) , { ( *out.borrow()  ).clone()  } , LvalueRef ::bind ( field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) ,   { std_basic_ios_char__std_char_traits_char__::fill_19 ( LvalueRef::bind(field!(this , __vbase_ptr).cloned() ) , ) }   , value , )
                                }))
                            )),
                        )
                    }
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        state,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    fn __insert_37_double(
        this: LvalueRef<Self>,
        mut value: f64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
        );
        if { std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        LvalueRef::bind((this).clone())
                    )
                );
                if {
                    temporary!(__tmp_107: Value<std_ostreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_ostreambuf_iterator_char__std_char_traits_char__::failed(
                            LvalueRef::bind(temporary!(
                                __tmp_107 = Rc::new(RefCell::new({
                                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_7 ( LvalueRef::bind((  { use_facet_35 ( LvalueRef ::bind ( (  { std_ios_base::_M_getloc ( LvalueRef::bind(field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) , ) }   ).const_cast() ) , ) }   ).const_cast() ) , { ( *out.borrow()  ).clone()  } , LvalueRef ::bind ( field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) ,   { std_basic_ios_char__std_char_traits_char__::fill_19 ( LvalueRef::bind(field!(this , __vbase_ptr).cloned() ) , ) }   , value , )
                                }))
                            )),
                        )
                    }
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        state,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_basic_ostream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_ostream_char__std_char_traits_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ostream_char__std_char_traits_char__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_shl_129(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    c: i8,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let c: Value<i8> = Rc::new(RefCell::new(c));
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind((out).clone()),
                c.as_pointer(),
                1_isize,
            )
        })
        .as_pointer(),
    );
}
pub fn operator_shl_130(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut text: Ptr<i8>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    if (text).is_null() {
        {
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(field!(out, __vbase_ptr).cloned()),
                1 as std__Ios_Iostate,
            )
        };
        return LvalueRef::bind((out).clone());
    }
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind((out).clone()),
                (text).clone(),
                (({ char_traits_length_131((text).clone()) }) as usize) as isize,
            )
        })
        .as_pointer(),
    );
}
pub fn operator_shl_132(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    text: LvalueRef<Const<Vec<i8>>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let text = text.const_cast();
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind((out).clone()),
                text.decay(),
                { ((*text.upgrade().deref()).len() - 1) as isize },
            )
        })
        .as_pointer(),
    );
}
pub fn endl_133(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                ({
                    std_basic_ostream_char__std_char_traits_char__::put(
                        LvalueRef::bind((out).clone()),
                        {
                            std_basic_ios_char__std_char_traits_char__::widen(
                                LvalueRef::bind(field!(out, __vbase_ptr).cloned()),
                                '\n' as i8,
                            )
                        },
                    )
                })
                .as_pointer(),
            ))
        })
        .as_pointer(),
    );
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_basic_istream_char__sentry {
    #[offset(0)]
    ok_: bool,
}
impl std_basic_istream_char__sentry {
    pub fn constructor_1(
        this: Ptr<Self>,
        stream: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
        mut keep_spaces: bool,
    ) {
        let stream = stream.as_pointer();
        field!(this, ok_).write(false);
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        if {
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        } {
            match ::libcc2rs::catch::<()>(&["..."], || {
                if !(({
                    std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                        field!(stream, __vbase_ptr).cloned(),
                    ))
                })
                .is_null())
                {
                    {
                        std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                                field!(stream, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                }
                if (!(keep_spaces))
                    && ((({
                        operator_bitand_45(
                            {
                                std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                    field!(stream, __vbase_ptr).cloned(),
                                    __base
                                )))
                            },
                            4096 as std__Ios_Fmtflags,
                        )
                    }) as i32)
                        != (((0) as std__Ios_Fmtflags) as i32))
                {
                    state = {
                        std_basic_istream_char__std_char_traits_char__::__skip_spaces(
                            LvalueRef::bind((stream).clone()),
                        )
                    };
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(stream, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
        }
        if ({
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                field!(stream, __vbase_ptr).cloned(),
            ))
        }) && ((state as i32) == ((0 as std__Ios_Iostate) as i32))
        {
            field!(this, ok_).write(true);
        } else {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(stream, __vbase_ptr).cloned()),
                    { operator_bitor_55(state, 4 as std__Ios_Iostate) },
                )
            };
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, ok_).read();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(136)]
pub struct std_basic_istream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    count_: isize,
}
impl std_basic_istream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istream_char__std_char_traits_char__>(c"Si"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_istream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_istream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (buffer).clone(),
            )
        };
    }
    pub fn operator_shr_9(
        this: LvalueRef<Self>,
        value: LvalueRef<i32>,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_istream_char__std_char_traits_char__::__extract_signed_51_int(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((value).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn get_21(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut c: i32 = ({ char_traits_eof_96() }) as i32;
        field!(this, count_).write(0_isize);
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), true)
        );
        if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            match ::libcc2rs::catch::<()>(&["..."], || {
                c = {
                    std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    }))
                };
                if { std_basic_istream_char__std_char_traits_char__::__is_end(c) } {
                    state = 2 as std__Ios_Iostate;
                } else {
                    field!(this, count_).write(1_isize);
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
        }
        ({
            std_basic_istream_char__std_char_traits_char__::__finish(
                LvalueRef::bind(this.clone()),
                state,
            )
        });
        return c;
    }
    pub fn ignore(
        this: LvalueRef<Self>,
        mut n: isize,
        delimiter: i32,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let delimiter: Value<i32> = Rc::new(RefCell::new(delimiter));
        field!(this, count_).write(0_isize);
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), true)
        );
        if ({ std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) })
            && (n > 0_isize)
        {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            let mut all: bool = n == ((<i64>::MAX) as isize);
            match ::libcc2rs::catch::<()>(&["..."], || {
                'loop_: while (all) || (field!(this, count_).read() < n) {
                    let c: Value<i32> = Rc::new(RefCell::new({
                        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    }));
                    if { std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() }) }
                    {
                        state = 2 as std__Ios_Iostate;
                        break;
                    }
                    if field!(this, count_).read() != ((<i64>::MAX) as isize) {
                        field!(this, count_).with_mut(|__v| {
                            __v.prefix_inc();
                        });
                    }
                    if {
                        char_traits_eq_int_type_97(
                            LvalueRef::bind(c.as_pointer()),
                            LvalueRef::bind(delimiter.as_pointer()),
                        )
                    } {
                        break;
                    }
                }
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        state,
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn seekg_37(
        this: LvalueRef<Self>,
        mut position: std_fpos___mbstate_t_,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::clear(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                {
                    operator_bitand_54(
                        {
                            std_basic_ios_char__std_char_traits_char__::rdstate(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        },
                        { operator_bitnot_56(2 as std__Ios_Iostate) },
                    )
                },
            )
        };
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), true)
        );
        if {
            temporary!(__tmp_108: Value<std_fpos___mbstate_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_109: Value<std_fpos___mbstate_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!({
                std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind(
                    field!(this, __vbase_ptr).cloned(),
                ))
            })) && ({
                temporary!(
                    __tmp_108 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__std_char_traits_char__::pubseekpos(
                            LvalueRef::bind({
                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                                )
                            }),
                            position,
                            8 as std__Ios_Openmode,
                        )
                    }))
                );
                temporary!(
                    __tmp_109,
                    std_fpos___mbstate_t_::constructor_2(__tmp_109.as_pointer(), -1_i32 as i64)
                );
                operator_eq_3(
                    LvalueRef::bind(__tmp_108.as_pointer()),
                    LvalueRef::bind(__tmp_109.as_pointer()),
                )
            })
        } {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                    4 as std__Ios_Iostate,
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn __is_end(c: i32) -> bool {
        let c: Value<i32> = Rc::new(RefCell::new(c));
        return {
            temporary!(__tmp_110: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_110 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32)));
                char_traits_eq_int_type_97(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_110.as_pointer()),
                )
            }
        };
    }
    pub fn __skip_spaces(this: LvalueRef<Self>) -> std__Ios_Iostate {
        let this = this.as_pointer();
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_34(LvalueRef::bind(
                ({
                    std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                        field!(this, __vbase_ptr).cloned(),
                        __base
                    )))
                })
                .const_cast(),
            ))
        })
        .const_cast();
        let c: Value<i32> = Rc::new(RefCell::new({
            std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind({
                std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    field!(this, __vbase_ptr).cloned(),
                ))
            }))
        }));
        'loop_: while (!({
            std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
        })) && ({
            std_ctype_char_::is_2(
                LvalueRef::bind((kinds).clone()),
                8192 as u16,
                ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer())) }) as i8,
            )
        }) {
            let __rhs = {
                std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind({
                    std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                        field!(this, __vbase_ptr).cloned(),
                    ))
                }))
            };
            (*c.borrow_mut()) = __rhs;
        }
        return if { std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() }) } {
            eofbit_79.with(|rc| *rc.borrow())
        } else {
            goodbit_81.with(|rc| *rc.borrow())
        };
    }
    fn constructor_2(this: Ptr<Self>) {
        Self::constructor_2_base(this, true)
    }
    fn constructor_2_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null(),
            )
        };
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::swap(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                LvalueRef::bind(field!(other, __vbase_ptr).cloned()),
            )
        };
        swap(
            ((field_ptr!(this, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
    }
    fn __finish(this: LvalueRef<Self>, state: std__Ios_Iostate) {
        let this = this.as_pointer();
        let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new(state));
        if field!(this, count_).read() == 0_isize {
            operator_bitor_assign_57(LvalueRef::bind(state.as_pointer()), 4 as std__Ios_Iostate);
        }
        if ((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32) {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                    { *state.borrow() },
                )
            };
        }
    }
    pub fn __get_word_41_class__lambda_at_istream_718_1__class__lambda_at_istream_718_1_(
        this: LvalueRef<Self>,
        mut n: isize,
        start: FnPtr<fn()>,
        put: FnPtr<fn(i8)>,
    ) -> bool {
        let this = this.as_pointer();
        let start: Value<FnPtr<fn()>> = Rc::new(RefCell::new(start));
        let put: Value<FnPtr<fn(i8)>> = Rc::new(RefCell::new(put));
        let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new(0 as std__Ios_Iostate));
        let mut read: isize = 0_isize;
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), false)
        );
        if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            match ::libcc2rs::catch::<()>(&["..."], || {
                {
                    (*start.borrow()).call()
                };
                let kinds: Ptr<std_ctype_char_> = ({
                    use_facet_34(LvalueRef::bind(
                        ({
                            std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                                field!(this, __vbase_ptr).cloned(),
                                __base
                            )))
                        })
                        .const_cast(),
                    ))
                })
                .const_cast();
                let c: Value<i32> = Rc::new(RefCell::new({
                    std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    }))
                }));
                'loop_: while (read < n)
                    && (!({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
                    }))
                    && (!({
                        std_ctype_char_::is_2(
                            LvalueRef::bind((kinds).clone()),
                            8192 as u16,
                            ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer())) })
                                as i8,
                        )
                    }))
                {
                    {
                        (*put.borrow()).call(
                            ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer())) })
                                as i8,
                        )
                    };
                    read.prefix_inc();
                    let __rhs = {
                        std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                    (*c.borrow_mut()) = __rhs;
                }
                if (read < n)
                    && ({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
                    })
                {
                    (*state.borrow_mut()) = 2 as std__Ios_Iostate;
                }
                ({
                    std_ios_base::width_12(
                        LvalueRef::bind(field_ptr!(field!(this, __vbase_ptr).cloned(), __base)),
                        0_isize,
                    )
                });
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if read == 0_isize {
                operator_bitor_assign_57(
                    LvalueRef::bind(state.as_pointer()),
                    4 as std__Ios_Iostate,
                );
            }
            if ((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        { *state.borrow() },
                    )
                };
            }
        }
        return if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            true
        } else {
            false
        };
    }
    pub fn __get_line_42_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        text: LvalueRef<Vec<i8>>,
        delimiter: i8,
    ) {
        let this = this.as_pointer();
        let text = text.as_pointer();
        let delimiter: Value<i8> = Rc::new(RefCell::new(delimiter));
        let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new(0 as std__Ios_Iostate));
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), true)
        );
        if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let mut extracted: bool = false;
            match ::libcc2rs::catch::<()>(&["..."], || {
                text.with_mut(|__b0| {
                    (*__b0).clear();
                    (*__b0).push(0)
                });
                let c: Value<i32> = Rc::new(RefCell::new({
                    std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    }))
                }));
                'loop_: while {
                    temporary!(__tmp_111: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    (!({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() })
                    })) && (!({
                        temporary!(
                            __tmp_111 = Rc::new(RefCell::new(
                                ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer()),) })
                                    as i8
                            ))
                        );
                        char_traits_eq_134(
                            LvalueRef::bind(__tmp_111.as_pointer()),
                            LvalueRef::bind(delimiter.as_pointer()),
                        )
                    }))
                } {
                    {
                        let mut __tmp_112 = {
                            ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer())) })
                                as i8
                        };
                        text.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(__tmp_112);
                            (*__b0).push(0)
                        })
                    };
                    extracted = true;
                    let __rhs = {
                        std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                    (*c.borrow_mut()) = __rhs;
                }
                if { std_basic_istream_char__std_char_traits_char__::__is_end({ *c.borrow() }) } {
                    (*state.borrow_mut()) = 2 as std__Ios_Iostate;
                } else {
                    extracted = true;
                    {
                        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                field!(this, __vbase_ptr).cloned(),
                            ))
                        }))
                    };
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if !(extracted) {
                operator_bitor_assign_57(
                    LvalueRef::bind(state.as_pointer()),
                    4 as std__Ios_Iostate,
                );
            }
            if ((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        { *state.borrow() },
                    )
                };
            }
        }
    }
    fn __extract_signed_51_int(
        this: LvalueRef<Self>,
        value: LvalueRef<i32>,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), false)
        );
        if { std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) } {
            let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new(0 as std__Ios_Iostate));
            match ::libcc2rs::catch::<()>(&["..."], || {
                let number: Value<i64> = Rc::new(RefCell::new(0_i64));
                object!(
                    in_,
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        LvalueRef::bind((this).clone())
                    )
                );
                let mut end: std_istreambuf_iterator_char__std_char_traits_char__ =
                    <std_istreambuf_iterator_char__std_char_traits_char__>::default();
                {
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::get_3(
                        LvalueRef::bind(
                            ({
                                use_facet_38(LvalueRef::bind(
                                    ({
                                        std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                                            field!(this, __vbase_ptr).cloned(),
                                            __base
                                        )))
                                    })
                                    .const_cast(),
                                ))
                            })
                            .const_cast(),
                        ),
                        { (*in_.borrow()).clone() },
                        (end).clone(),
                        LvalueRef::bind(field_ptr!(field!(this, __vbase_ptr).cloned(), __base)),
                        LvalueRef::bind(state.as_pointer()),
                        LvalueRef::bind(number.as_pointer()),
                    )
                };
                if (*number.borrow()) < ((<i32>::MIN) as i64) {
                    operator_bitor_assign_57(
                        LvalueRef::bind(state.as_pointer()),
                        4 as std__Ios_Iostate,
                    );
                    let __rhs = <i32>::MIN;
                    value.write(__rhs);
                } else if (*number.borrow()) > ((<i32>::MAX) as i64) {
                    operator_bitor_assign_57(
                        LvalueRef::bind(state.as_pointer()),
                        4 as std__Ios_Iostate,
                    );
                    let __rhs = <i32>::MAX;
                    value.write(__rhs);
                } else {
                    value.write({ (*number.borrow()) as i32 });
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            field!(this, __vbase_ptr).cloned(),
                        ))
                    };
                }
                _ => unreachable!(),
            };
            if ((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32) {
                {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                        { *state.borrow() },
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_basic_istream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, count_).write(0_isize);
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_istream_char__std_char_traits_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_basic_istream_char__std_char_traits_char__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_shr_135(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    text: LvalueRef<Vec<i8>>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_pointer();
    let text = text.as_pointer();
    let mut n: isize = {
        std_ios_base::width_11(LvalueRef::bind(field_ptr!(
            field!(in_, __vbase_ptr).cloned(),
            __base
        )))
    };
    {
        std_basic_istream_char__std_char_traits_char__::__get_word_41_class__lambda_at_istream_718_1__class__lambda_at_istream_718_1_ ( LvalueRef::bind((in_ ).clone()) ,   if   n > 0_isize   {   n as i64   } else { <i64 >::MAX } as isize   , lambda! ( { let text : Ptr< Vec<i8> > = (text ).clone() ;
} , | | { text.with_mut(|__b0| {(*__b0).clear(); (*__b0).push(0)}) ;
} ) , lambda! ( { let text : Ptr< Vec<i8> > = (text ).clone() ;
} , | mut c : i8 , | { { let mut __tmp_113 = { c  }; text.with_mut(|__b0| {(*__b0).pop(); (*__b0).push( __tmp_113  ); (*__b0).push(0)}) } ;
} ) , )
    };
    return LvalueRef::bind((in_).clone());
}
pub fn getline_136(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    text: LvalueRef<Vec<i8>>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_pointer();
    let text = text.as_pointer();
    {
        std_basic_istream_char__std_char_traits_char__::__get_line_42_class_std_basic_string_char_(
            LvalueRef::bind((in_).clone()),
            LvalueRef::bind((text).clone()),
            {
                std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(field!(in_, __vbase_ptr).cloned()),
                    '\n' as i8,
                )
            },
        )
    };
    return LvalueRef::bind((in_).clone());
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(392)]
pub struct std_basic_iostream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(136)]
    pub __base: std_basic_istream_char__std_char_traits_char__,
    #[offset(232)]
    #[byte_size(128)]
    pub __base_1: std_basic_ostream_char__std_char_traits_char__,
}
impl std_basic_iostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_iostream_char__std_char_traits_char__>(c"Sd"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_iostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_iostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_iostream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_iostream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_iostream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_iostream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {
    fn constructor_2(this: Ptr<Self>) {
        Self::constructor_2_base(this, true)
    }
    fn constructor_2_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_istream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base),
            false,
        );
        (field_ptr!(field_ptr!(this, __base_1), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_ostream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base_1),
            false,
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_iostream_char__std_char_traits_char__::__VTABLE_0,
        ));
    }
}
impl Destructible for std_basic_iostream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_iostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base_1)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
pub fn __cpp2rust_file_mode_137(mut mode: std__Ios_Openmode) -> Ptr<i8> {
    let mut bits: i32 = ({
        operator_bitand_50(mode, {
            operator_bitnot_52({
                operator_bitor_51(2 as std__Ios_Openmode, 4 as std__Ios_Openmode)
            })
        })
    }) as i32;
    let mut binary: bool = (({ operator_bitand_50(mode, 4 as std__Ios_Openmode) }) as i32)
        != (((0) as std__Ios_Openmode) as i32);
    let mut in_: i32 = (8 as std__Ios_Openmode) as i32;
    let mut out: i32 = (16 as std__Ios_Openmode) as i32;
    let mut trunc: i32 = (32 as std__Ios_Openmode) as i32;
    let mut app: i32 = (1 as std__Ios_Openmode) as i32;
    let mut noreplace: i32 = std__Ios_Openmode__S_noreplace as i32;
    if (bits == out) || (bits == (out | trunc)) {
        return if binary {
            Ptr::<i8>::from_string_literal(b"wb")
        } else {
            Ptr::<i8>::from_string_literal(b"w")
        };
    }
    if (bits == (out | app)) || (bits == app) {
        return if binary {
            Ptr::<i8>::from_string_literal(b"ab")
        } else {
            Ptr::<i8>::from_string_literal(b"a")
        };
    }
    if bits == in_ {
        return if binary {
            Ptr::<i8>::from_string_literal(b"rb")
        } else {
            Ptr::<i8>::from_string_literal(b"r")
        };
    }
    if bits == (in_ | out) {
        return if binary {
            Ptr::<i8>::from_string_literal(b"r+b")
        } else {
            Ptr::<i8>::from_string_literal(b"r+")
        };
    }
    if bits == ((in_ | out) | trunc) {
        return if binary {
            Ptr::<i8>::from_string_literal(b"w+b")
        } else {
            Ptr::<i8>::from_string_literal(b"w+")
        };
    }
    if (bits == ((in_ | out) | app)) || (bits == (in_ | app)) {
        return if binary {
            Ptr::<i8>::from_string_literal(b"a+b")
        } else {
            Ptr::<i8>::from_string_literal(b"a+")
        };
    }
    if (bits == (out | noreplace)) || (bits == ((out | trunc) | noreplace)) {
        return if binary {
            Ptr::<i8>::from_string_literal(b"wbx")
        } else {
            Ptr::<i8>::from_string_literal(b"wx")
        };
    }
    if bits == (((in_ | out) | trunc) | noreplace) {
        return if binary {
            Ptr::<i8>::from_string_literal(b"w+bx")
        } else {
            Ptr::<i8>::from_string_literal(b"w+x")
        };
    }
    return Ptr::<i8>::null();
}
thread_local!(
    static __size_138: Value<usize> = Rc::new(RefCell::new(8192_usize));
);
#[derive(TypeTraits, CppRecord)]
#[byte_size(192)]
pub struct std_basic_filebuf_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    #[byte_size(8)]
    file_: Ptr<CFile>,
    #[offset(72)]
    mode_: std__Ios_Openmode,
    #[offset(76)]
    writing_: bool,
    #[offset(77)]
    reading_: bool,
    #[offset(80)]
    #[byte_size(8)]
    state_: __mbstate_t,
    #[offset(88)]
    #[byte_size(8)]
    read_state_: __mbstate_t,
    #[offset(96)]
    #[byte_size(8)]
    buffer_: Ptr<i8>,
    #[offset(104)]
    buffer_size_: usize,
    #[offset(112)]
    #[byte_size(24)]
    chars_: CxxVector<i8>,
    #[offset(136)]
    #[byte_size(24)]
    bytes_: CxxVector<i8>,
    #[offset(160)]
    buffer_position_: i64,
    #[offset(168)]
    next_: usize,
    #[offset(176)]
    kept_: usize,
    #[offset(184)]
    put_back_: usize,
}
impl std_basic_filebuf_char__std_char_traits_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std_basic_filebuf_char__std_char_traits_char__>(
                c"St13basic_filebufIcSt11char_traitsIcEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_filebuf_char__std_char_traits_char__, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std_basic_filebuf_char__std_char_traits_char__>()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_filebuf_char__std_char_traits_char__, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_filebuf_char__std_char_traits_char__, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| {
                std_basic_filebuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                                offset_of_field!(
                                    std_basic_filebuf_char__std_char_traits_char__,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_filebuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                                offset_of_field!(
                                    std_basic_filebuf_char__std_char_traits_char__,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_filebuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                                offset_of_field!(
                                    std_basic_filebuf_char__std_char_traits_char__,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_filebuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                                offset_of_field!(
                                    std_basic_filebuf_char__std_char_traits_char__,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| {
                std_basic_filebuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                            offset_of_field!(
                                std_basic_filebuf_char__std_char_traits_char__,
                                __base
                            ),
                        ),
                ))
            },
            showmanyc: |__this| {
                std_basic_filebuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                            offset_of_field!(
                                std_basic_filebuf_char__std_char_traits_char__,
                                __base
                            ),
                        ),
                ))
            },
            xsgetn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std_basic_filebuf_char__std_char_traits_char__::underflow(LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                            offset_of_field!(
                                std_basic_filebuf_char__std_char_traits_char__,
                                __base
                            ),
                        ),
                ))
            },
            uflow: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            pbackfail: |__this, __a0| {
                std_basic_filebuf_char__std_char_traits_char__::pbackfail(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                                offset_of_field!(
                                    std_basic_filebuf_char__std_char_traits_char__,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std_basic_filebuf_char__std_char_traits_char__::overflow(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std_basic_filebuf_char__std_char_traits_char__>(
                                offset_of_field!(
                                    std_basic_filebuf_char__std_char_traits_char__,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                )
            },
        };
    pub fn showmanyc_virtual(
        this: LvalueRef<std_basic_filebuf_char__std_char_traits_char__>,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::showmanyc_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn underflow_virtual(
        this: LvalueRef<std_basic_filebuf_char__std_char_traits_char__>,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn pbackfail_virtual(
        this: LvalueRef<std_basic_filebuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn overflow_virtual(
        this: LvalueRef<std_basic_filebuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_filebuf_char__std_char_traits_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        std_basic_streambuf_char__std_char_traits_char__::setbuf_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn seekoff_virtual(
        this: LvalueRef<std_basic_filebuf_char__std_char_traits_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekoff_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
            __a2,
        )
    }
    pub fn seekpos_virtual(
        this: LvalueRef<std_basic_filebuf_char__std_char_traits_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekpos_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn sync_virtual(this: LvalueRef<std_basic_filebuf_char__std_char_traits_char__>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn imbue_virtual(
        this: LvalueRef<std_basic_filebuf_char__std_char_traits_char__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        std_basic_streambuf_char__std_char_traits_char__::imbue_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std_basic_filebuf_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_filebuf_char__std_char_traits_char__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_filebuf_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_filebuf_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_filebuf_char__std_char_traits_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_filebuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        field!(this, file_).write(Ptr::null());
        field!(this, mode_).write((0) as std__Ios_Openmode);
        field!(this, writing_).write(false);
        field!(this, reading_).write(false);
        field!(this, state_).write(<__mbstate_t>::default());
        field!(this, read_state_).write(<__mbstate_t>::default());
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, buffer_size_).write(8192 as usize);
        CxxVector::construct(field_ptr!(this, chars_), ());
        CxxVector::construct(field_ptr!(this, bytes_), ());
        field!(this, buffer_position_).write(0_i64);
        field!(this, next_).write(0_usize);
        field!(this, kept_).write(0_usize);
        field!(this, put_back_).write(0_usize);
    }
    pub fn is_open(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, file_).cloned()).is_null());
    }
    pub fn open_9(
        this: LvalueRef<Self>,
        mut name: Ptr<i8>,
        mut mode: std__Ios_Openmode,
    ) -> Ptr<std_basic_filebuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let mut flags: Ptr<i8> = { __cpp2rust_file_mode_137(mode) };
        if (!((field!(this, file_).cloned()).is_null())) || ((flags).is_null()) {
            return Ptr::<std_basic_filebuf_char__std_char_traits_char__>::null();
        }
        let __rhs = match CFile::open(&(name).to_c_u8_bytes(), &(flags).to_c_u8_bytes()) {
            Some(__f) => Ptr::alloc(__f),
            None => Ptr::null(),
        };
        field!(this, file_).write(__rhs);
        if (field!(this, file_).cloned()).is_null() {
            return Ptr::<std_basic_filebuf_char__std_char_traits_char__>::null();
        }
        libcc2rs::c_setvbuf(field!(this, file_).cloned(), 2);
        field!(this, mode_).write(mode);
        if (({ operator_bitand_50(mode, 1 as std__Ios_Openmode) }) as i32)
            != (((0) as std__Ios_Openmode) as i32)
        {
            operator_bitor_assign_53(
                LvalueRef::bind(field_ptr!(this, mode_)),
                16 as std__Ios_Openmode,
            );
        }
        field!(this, writing_).write(false);
        field!(this, reading_).write(false);
        field!(this, state_).write(<__mbstate_t>::default());
        if ((({ operator_bitand_50(mode, 2 as std__Ios_Openmode) }) as i32)
            != (((0) as std__Ios_Openmode) as i32))
            && (match (field!(this, file_).cloned())
                .with_mut(|__f| __f.seek(0_i64, ::libc::SEEK_END))
            {
                -1 => -1,
                _ => 0,
            } != 0)
        {
            {
                std_basic_filebuf_char__std_char_traits_char__::close(LvalueRef::bind(this.clone()))
            };
            return Ptr::<std_basic_filebuf_char__std_char_traits_char__>::null();
        }
        return (this).clone();
    }
    pub fn close(this: LvalueRef<Self>) -> Ptr<std_basic_filebuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if (field!(this, file_).cloned()).is_null() {
            return Ptr::<std_basic_filebuf_char__std_char_traits_char__>::null();
        }
        return if {
            std_basic_filebuf_char__std_char_traits_char__::__close(LvalueRef::bind(this.clone()))
        } {
            (this).clone()
        } else {
            Ptr::<std_basic_filebuf_char__std_char_traits_char__>::null()
        };
    }
    fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        if !({
            std_basic_filebuf_char__std_char_traits_char__::__can(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        }) {
            return -1_i32 as isize;
        }
        let mut n: isize = (({
            std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) - ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })) as i64 as isize;
        let conversion: Ptr<std_codecvt_char__char____mbstate_t_> = ({
            std_basic_filebuf_char__std_char_traits_char__::__codecvt(LvalueRef::bind(this.clone()))
        })
        .const_cast();
        if (!(field!(this, writing_).read()))
            && (({
                std___cpp2rust_codecvt_char__char____mbstate_t_::encoding(LvalueRef::bind(
                    field_ptr!(conversion, __base),
                ))
            }) >= 0)
        {
            let mut position: i64 = (field!(this, file_).cloned()).with(|__f| __f.tell());
            if (position >= 0_i64)
                && (match (field!(this, file_).cloned())
                    .with_mut(|__f| __f.seek(0_i64, ::libc::SEEK_END))
                {
                    -1 => -1,
                    _ => 0,
                } == 0)
            {
                n = {
                    ((n as i64)
                        + ({
                            ({ (field!(this, file_).cloned()).with(|__f| __f.tell()) } - {
                                position
                            })
                        } / {
                            ({
                                std___cpp2rust_codecvt_char__char____mbstate_t_::max_length(
                                    LvalueRef::bind(field_ptr!(conversion, __base)),
                                )
                            }) as i64
                        })) as isize
                };
                match (field!(this, file_).cloned())
                    .with_mut(|__f| __f.seek(position, ::libc::SEEK_SET))
                {
                    -1 => -1,
                    _ => 0,
                };
            }
        }
        return n;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if !({
            std_basic_filebuf_char__std_char_traits_char__::__can(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        }) {
            return ({ char_traits_eof_96() }) as i32;
        }
        if field!(this, writing_).read() {
            if !({
                std_basic_filebuf_char__std_char_traits_char__::__write_pending(LvalueRef::bind(
                    this.clone(),
                ))
            }) {
                return ({ char_traits_eof_96() }) as i32;
            }
            match (field!(this, file_).cloned()).with_mut(|__f| __f.seek(0_i64, ::libc::SEEK_CUR)) {
                -1 => -1,
                _ => 0,
            };
            {
                std_basic_filebuf_char__std_char_traits_char__::__stop(LvalueRef::bind(
                    this.clone(),
                ))
            };
        }
        if (field!(this, reading_).read())
            && (({
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }) != ({
                std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            }))
        {
            return ({
                char_traits_to_int_type_98(LvalueRef::bind({
                    std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }))
            }) as i32;
        }
        ({
            std_basic_filebuf_char__std_char_traits_char__::__allocate(LvalueRef::bind(
                this.clone(),
            ))
        });
        let mut data: Ptr<i8> = {
            std_basic_filebuf_char__std_char_traits_char__::__data(LvalueRef::bind(this.clone()))
        };
        field!(this, kept_).write(0_usize);
        if (field!(this, reading_).read())
            && (({
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }) != ({
                std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            }))
            && (field!(this, buffer_size_).read() > 2_usize)
        {
            let __rhs = elem!(
                {
                    std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
                -1_i32
            )
            .read();
            elem!(data, 0).write(__rhs);
            field!(this, kept_).write(1_usize);
        }
        field!(this, put_back_).write(0_usize);
        let mut read: usize = {
            std_basic_filebuf_char__std_char_traits_char__::__read(
                LvalueRef::bind(this.clone()),
                field!(this, kept_).read(),
            )
        };
        field!(this, reading_).write(true);
        {
            std_basic_streambuf_char__std_char_traits_char__::setg(
                LvalueRef::bind(field_ptr!(this, __base)),
                (data).clone(),
                data.offset((field!(this, kept_).read()) as isize),
                data.offset((field!(this, kept_).read()) as isize)
                    .offset((read) as isize),
            )
        };
        return if read != 0_usize {
            ({
                char_traits_to_int_type_98(LvalueRef::bind({
                    std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }))
            }) as i32
        } else {
            ({ char_traits_eof_96() }) as i32
        };
    }
    fn pbackfail(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if (!({
            std_basic_filebuf_char__std_char_traits_char__::__can(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        })) || (field!(this, writing_).read())
        {
            return ({ char_traits_eof_96() }) as i32;
        }
        let mut has_put_back: bool = field!(this, put_back_).read()
            > (((({
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }) - ({
                std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            })) as i64) as usize);
        if ({
            std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) == ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) {
            if {
                temporary!(__tmp_114: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_117: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_114 = Rc::new(RefCell::new(
                            if {
                                temporary!(__tmp_115: Value<std_fpos___mbstate_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                temporary!(__tmp_116: Value<std_fpos___mbstate_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                {
                                    temporary!(
                                        __tmp_115 = Rc::new(RefCell::new({
                                            std_basic_filebuf_char__std_char_traits_char__::seekoff_virtual ( LvalueRef::bind(this.clone()) ,   - 1_i32 as i64   ,  1 as std__Ios_Seekdir   ,   { operator_bitor_51 (  8 as std__Ios_Openmode   ,  16 as std__Ios_Openmode   , ) }   , )
                                        }))
                                    );
                                    temporary!(
                                        __tmp_116,
                                        std_fpos___mbstate_t_::constructor_2(
                                            __tmp_116.as_pointer(),
                                            -1_i32 as i64
                                        )
                                    );
                                    operator_eq_3(
                                        LvalueRef::bind(__tmp_115.as_pointer()),
                                        LvalueRef::bind(__tmp_116.as_pointer()),
                                    )
                                }
                            } {
                                ({ char_traits_eof_96() }) as i32
                            } else {
                                {
                                    std_basic_filebuf_char__std_char_traits_char__::underflow_virtual ( LvalueRef::bind(this.clone()) , )
                                }
                            }
                        ))
                    );
                    temporary!(
                        __tmp_117 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32))
                    );
                    char_traits_eq_int_type_97(
                        LvalueRef::bind(__tmp_114.as_pointer()),
                        LvalueRef::bind(__tmp_117.as_pointer()),
                    )
                }
            } {
                return ({ char_traits_eof_96() }) as i32;
            }
        } else {
            {
                std_basic_streambuf_char__std_char_traits_char__::gbump(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    -1_i32,
                )
            };
        }
        if {
            temporary!(__tmp_118: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_118 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32)));
                char_traits_eq_int_type_97(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_118.as_pointer()),
                )
            }
        } {
            return ({ char_traits_not_eof_139(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        if {
            temporary!(__tmp_119: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_119 = Rc::new(RefCell::new(
                        ({
                            char_traits_to_int_type_98(LvalueRef::bind({
                                std_basic_streambuf_char__std_char_traits_char__::gptr(
                                    LvalueRef::bind(field_ptr!(this, __base)),
                                )
                            }))
                        }) as i32
                    ))
                );
                char_traits_eq_int_type_97(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_119.as_pointer()),
                )
            })
        } {
            if has_put_back {
                return ({ char_traits_eof_96() }) as i32;
            }
            let __rhs = ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer())) }) as i8;
            ({
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            })
            .write(__rhs);
            let __rhs = (((({
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }) - ({
                std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                    field_ptr!(this, __base),
                ))
            })) as i64) as usize)
                .wrapping_add(1_usize);
            field!(this, put_back_).write(__rhs);
        }
        return *c.borrow();
    }
    fn overflow(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if !({
            std_basic_filebuf_char__std_char_traits_char__::__can(
                LvalueRef::bind(this.clone()),
                16 as std__Ios_Openmode,
            )
        }) {
            return ({ char_traits_eof_96() }) as i32;
        }
        let mut has_char: bool = {
            temporary!(__tmp_120: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_120 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32)));
                char_traits_eq_int_type_97(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_120.as_pointer()),
                )
            })
        };
        let mut starts: bool = !(field!(this, writing_).read());
        if (starts)
            && (!({
                std_basic_filebuf_char__std_char_traits_char__::__start_writing(LvalueRef::bind(
                    this.clone(),
                ))
            }))
        {
            return ({ char_traits_eof_96() }) as i32;
        }
        if has_char {
            let __rhs = ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer())) }) as i8;
            ({
                std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            })
            .write(__rhs);
            {
                std_basic_streambuf_char__std_char_traits_char__::pbump(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    1,
                )
            };
        }
        let mut is_buffered: bool = (starts) && (field!(this, buffer_size_).read() > 1_usize);
        return if (is_buffered)
            || ({
                std_basic_filebuf_char__std_char_traits_char__::__write_pending(LvalueRef::bind(
                    this.clone(),
                ))
            }) {
            ({ char_traits_not_eof_139(LvalueRef::bind(c.as_pointer())) }) as i32
        } else {
            ({ char_traits_eof_96() }) as i32
        };
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if !({
            std_basic_filebuf_char__std_char_traits_char__::is_open(LvalueRef::bind(this.clone()))
        }) {
            if ((chars).is_null()) && (n == 0_isize) {
                field!(this, buffer_).write(Ptr::<i8>::null());
                field!(this, buffer_size_).write(1_usize);
            } else if (!((chars).is_null())) && (n > 0_isize) {
                field!(this, buffer_).write((chars).clone());
                field!(this, buffer_size_).write(n as usize);
            }
        }
        return field_ptr!(this, __base);
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let mut width: i32 = if !((field!(this, file_).cloned()).is_null()) {
            {
                std___cpp2rust_codecvt_char__char____mbstate_t_::encoding(LvalueRef::bind(
                    field_ptr!(
                        ({
                            std_basic_filebuf_char__std_char_traits_char__::__codecvt(
                                LvalueRef::bind(this.clone()),
                            )
                        })
                        .const_cast(),
                        __base
                    ),
                ))
            }
        } else {
            0
        };
        if width < 0 {
            width = 0;
        }
        if ((field!(this, file_).cloned()).is_null()) || ((offset != 0_i64) && (width <= 0)) {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        let state: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
        if (from as i32) != ((1 as std__Ios_Seekdir) as i32) {
            return {
                std_basic_filebuf_char__std_char_traits_char__::__seek(
                    LvalueRef::bind(this.clone()),
                    offset * (width as i64),
                    if (from as i32) == ((0 as std__Ios_Seekdir) as i32) {
                        ::libc::SEEK_SET
                    } else {
                        ::libc::SEEK_END
                    },
                    { *state.borrow() },
                )
            };
        }
        if field!(this, writing_).read() {
            if (offset != 0_i64)
                || (!({
                    std___cpp2rust_codecvt_char__char____mbstate_t_::always_noconv(LvalueRef::bind(
                        field_ptr!(
                            ({
                                std_basic_filebuf_char__std_char_traits_char__::__codecvt(
                                    LvalueRef::bind(this.clone()),
                                )
                            })
                            .const_cast(),
                            __base
                        ),
                    ))
                }))
            {
                return {
                    std_basic_filebuf_char__std_char_traits_char__::__seek(
                        LvalueRef::bind(this.clone()),
                        offset * (width as i64),
                        ::libc::SEEK_CUR,
                        { *state.borrow() },
                    )
                };
            }
            let mut position: i64 = (field!(this, file_).cloned()).with(|__f| __f.tell());
            return if position < 0_i64 {
                {
                    let __v: Value<std_fpos___mbstate_t_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            } else {
                {
                    let __v: Value<std_fpos___mbstate_t_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_fpos___mbstate_t_::constructor_2(
                        __v.as_pointer(),
                        position
                            + ((({
                                std_basic_streambuf_char__std_char_traits_char__::pptr(
                                    LvalueRef::bind(field_ptr!(this, __base)),
                                )
                            }) - ({
                                std_basic_streambuf_char__std_char_traits_char__::pbase(
                                    LvalueRef::bind(field_ptr!(this, __base)),
                                )
                            })) as i64),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
        }
        let mut position: i64 = if field!(this, reading_).read() {
            {
                std_basic_filebuf_char__std_char_traits_char__::__tell_read(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(state.as_pointer()),
                )
            }
        } else {
            (field!(this, file_).cloned()).with(|__f| __f.tell())
        };
        if (position < 0_i64) || (offset != 0_i64) {
            return if position < 0_i64 {
                {
                    let __v: Value<std_fpos___mbstate_t_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            } else {
                {
                    std_basic_filebuf_char__std_char_traits_char__::__seek(
                        LvalueRef::bind(this.clone()),
                        position + (offset * (width as i64)),
                        ::libc::SEEK_SET,
                        { *state.borrow() },
                    )
                }
            };
        }
        object!(result, std_fpos___mbstate_t_::constructor_2(position));
        {
            std_fpos___mbstate_t_::state_5(LvalueRef::bind(result.as_pointer()), {
                if field!(this, reading_).read() {
                    *state.borrow()
                } else {
                    field!(this, state_).read()
                }
            })
        };
        return *result.borrow();
    }
    fn seekpos(
        this: LvalueRef<Self>,
        position: std_fpos___mbstate_t_,
        mut _a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let position: Value<std_fpos___mbstate_t_> = Rc::new(RefCell::new(position));
        return if (field!(this, file_).cloned()).is_null() {
            {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        } else {
            {
                std_basic_filebuf_char__std_char_traits_char__::__seek(
                    LvalueRef::bind(this.clone()),
                    { std_fpos___mbstate_t_::to_i64(LvalueRef::bind(position.as_pointer())) },
                    ::libc::SEEK_SET,
                    { std_fpos___mbstate_t_::state_4(LvalueRef::bind(position.as_pointer())) },
                )
            }
        };
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if (!(field!(this, writing_).read()))
            || (({
                std_basic_filebuf_char__std_char_traits_char__::__write_pending(LvalueRef::bind(
                    this.clone(),
                ))
            }) && (libcc2rs::c_fflush(field!(this, file_).cloned()) == 0))
        {
            0
        } else {
            -1_i32
        };
    }
    fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        if field!(this, writing_).read() {
            {
                std_basic_filebuf_char__std_char_traits_char__::__write_pending(LvalueRef::bind(
                    this.clone(),
                ))
            };
        }
    }
    fn __can(this: LvalueRef<Const<Self>>, mut mode: std__Ios_Openmode) -> bool {
        let this = this.const_cast();
        return (!((field!(this, file_).cloned()).is_null()))
            && ((({ operator_bitand_50(field!(this, mode_).read(), mode) }) as i32)
                != (((0) as std__Ios_Openmode) as i32));
    }
    fn __codecvt(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_codecvt_char__char____mbstate_t_>> {
        let this = this.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_121: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_121, {
                    std_basic_streambuf_char__std_char_traits_char__::getloc(
                        LvalueRef::bind(field_ptr!(this, __base)),
                        __tmp_121.as_pointer(),
                    )
                });
                use_facet_37(LvalueRef::bind(__tmp_121.as_pointer()))
            })
            .const_cast()
        });
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return if !((field!(this, buffer_).cloned()).is_null()) {
            field!(this, buffer_).cloned()
        } else {
            { ((*this.upgrade().deref()).chars_).data() }
        };
    }
    fn __allocate(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((field!(this, buffer_).cloned()).is_null())
            && (((*this.upgrade().deref()).chars_).empty())
        {
            CxxVector::resize(
                (field_ptr!(this, chars_)).bind_lvalue(),
                field!(this, buffer_size_).read(),
            );
        }
    }
    fn __set_pointers(this: LvalueRef<Self>, mut read: usize, mut size: usize, mut written: usize) {
        let this = this.as_pointer();
        {
            std_basic_streambuf_char__std_char_traits_char__::setg(
                LvalueRef::bind(field_ptr!(this, __base)),
                Ptr::<i8>::null(),
                Ptr::<i8>::null(),
                Ptr::<i8>::null(),
            )
        };
        {
            std_basic_streambuf_char__std_char_traits_char__::setp(
                LvalueRef::bind(field_ptr!(this, __base)),
                Ptr::<i8>::null(),
                Ptr::<i8>::null(),
            )
        };
        let mut data: Ptr<i8> = {
            std_basic_filebuf_char__std_char_traits_char__::__data(LvalueRef::bind(this.clone()))
        };
        if field!(this, reading_).read() {
            {
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    data.offset((read) as isize),
                    data.offset((size) as isize),
                )
            };
        }
        if field!(this, writing_).read() {
            {
                std_basic_streambuf_char__std_char_traits_char__::setp(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    data.offset((field!(this, buffer_size_).read()) as isize)
                        .offset(-((1) as isize)),
                )
            };
            {
                std_basic_streambuf_char__std_char_traits_char__::pbump(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    written as i32,
                )
            };
        }
    }
    fn __stop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, writing_).write(false);
        field!(this, reading_).write(false);
        {
            std_basic_streambuf_char__std_char_traits_char__::setg(
                LvalueRef::bind(field_ptr!(this, __base)),
                Ptr::<i8>::null(),
                Ptr::<i8>::null(),
                Ptr::<i8>::null(),
            )
        };
        {
            std_basic_streambuf_char__std_char_traits_char__::setp(
                LvalueRef::bind(field_ptr!(this, __base)),
                Ptr::<i8>::null(),
                Ptr::<i8>::null(),
            )
        };
        CxxVector::clear((field_ptr!(this, bytes_)).bind_lvalue());
        field!(this, next_).write(0_usize);
        field!(this, kept_).write(0_usize);
        field!(this, put_back_).write(0_usize);
    }
    fn __start_writing(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        if field!(this, reading_).read() {
            let state: Value<__mbstate_t> = Rc::new(RefCell::new(<__mbstate_t>::default()));
            let mut position: i64 = {
                std_basic_filebuf_char__std_char_traits_char__::__tell_read(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(state.as_pointer()),
                )
            };
            if {
                temporary!(__tmp_122: Value<std_fpos___mbstate_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_123: Value<std_fpos___mbstate_t_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_122 = Rc::new(RefCell::new({
                            std_basic_filebuf_char__std_char_traits_char__::__seek(
                                LvalueRef::bind(this.clone()),
                                position,
                                ::libc::SEEK_SET,
                                { *state.borrow() },
                            )
                        }))
                    );
                    temporary!(
                        __tmp_123,
                        std_fpos___mbstate_t_::constructor_2(__tmp_123.as_pointer(), -1_i32 as i64)
                    );
                    operator_eq_3(
                        LvalueRef::bind(__tmp_122.as_pointer()),
                        LvalueRef::bind(__tmp_123.as_pointer()),
                    )
                }
            } {
                return false;
            }
        }
        ({
            std_basic_filebuf_char__std_char_traits_char__::__allocate(LvalueRef::bind(
                this.clone(),
            ))
        });
        field!(this, writing_).write(true);
        {
            std_basic_filebuf_char__std_char_traits_char__::__set_pointers(
                LvalueRef::bind(this.clone()),
                0_usize,
                0_usize,
                0_usize,
            )
        };
        return true;
    }
    fn __read(this: LvalueRef<Self>, mut begin: usize) -> usize {
        let this = this.as_pointer();
        let conversion: Ptr<std_codecvt_char__char____mbstate_t_> = ({
            std_basic_filebuf_char__std_char_traits_char__::__codecvt(LvalueRef::bind(this.clone()))
        })
        .const_cast();
        let mut to: Ptr<i8> = ({
            std_basic_filebuf_char__std_char_traits_char__::__data(LvalueRef::bind(this.clone()))
        })
        .offset((begin) as isize);
        let mut room: usize = (if field!(this, buffer_size_).read() > 1_usize {
            (field!(this, buffer_size_).read()).wrapping_sub(1_usize)
        } else {
            1_usize
        })
        .wrapping_sub(begin);
        {
            temporary!(__tmp_124: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_127: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_126: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_125: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::erase_range(
                (field_ptr!(this, bytes_)).bind_lvalue(),
                (temporary!(
                    __tmp_124,
                    Constructor::construct(
                        __tmp_124.as_pointer(),
                        (
                            (({
                                Rc::new(RefCell::new(((*this.upgrade().deref()).bytes_).begin()))
                            })
                            .as_pointer())
                            .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_125,
                    Constructor::construct(
                        __tmp_125.as_pointer(),
                        ((temporary!(__tmp_126, {
                            let __n: Value<isize> =
                                Rc::new(RefCell::new((field!(this, next_).read() as i64) as isize));
                            Addition::addition(
                                __tmp_126.as_pointer(),
                                (temporary!(
                                    __tmp_127 = Rc::new(RefCell::new(
                                        ((*this.upgrade().deref()).bytes_).begin()
                                    ))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        field!(this, next_).write(0_usize);
        field!(this, read_state_).write(field!(this, state_).read());
        'loop_: while true {
            let mut old: usize = ((*this.upgrade().deref()).bytes_).size();
            let mut wanted: usize = if (room < (8192 as usize).wrapping_div(2_usize))
                && ({
                    std___cpp2rust_codecvt_char__char____mbstate_t_::always_noconv(LvalueRef::bind(
                        field_ptr!(conversion, __base),
                    ))
                }) {
                room
            } else {
                (8192 as usize).wrapping_div(2_usize)
            };
            CxxVector::resize(
                (field_ptr!(this, bytes_)).bind_lvalue(),
                (old).wrapping_add(wanted),
            );
            libcc2rs::cpp2rust_errno().write(0);
            let mut n: usize = libcc2rs::c_fread(
                (({ ((*this.upgrade().deref()).bytes_).data() }).offset((old) as isize)).to_any(),
                1_usize,
                wanted,
                field!(this, file_).cloned(),
            );
            CxxVector::resize(
                (field_ptr!(this, bytes_)).bind_lvalue(),
                (old).wrapping_add(n),
            );
            if (n == 0_usize) && ((field!(this, file_).cloned()).with(|__f| __f.err) as i32 != 0) {
                {
                    temporary!(__tmp_128: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_ios_base_failure as ZeroInitialization>::zero_init(),
                            );
                            std_ios_base_failure::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(
                                    b"basic_filebuf::underflow error reading the file",
                                ),
                                LvalueRef::bind(temporary!(
                                    __tmp_128,
                                    std_error_code::constructor_2(
                                        __tmp_128.as_pointer(),
                                        libcc2rs::cpp2rust_errno().read(),
                                        LvalueRef::bind(({ system_category_41() }).const_cast())
                                    )
                                )),
                            );
                            __p
                        },
                        "ios_base::failure",
                        [
                            ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }))
                            }),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                                }))
                            }),
                        ],
                    )
                };
            }
            let __rhs = { (field!(this, file_).cloned()).with(|__f| __f.tell()) } - {
                (((*this.upgrade().deref()).bytes_).size()) as i64
            };
            field!(this, buffer_position_).write(__rhs);
            if ((*this.upgrade().deref()).bytes_).empty() {
                return 0_usize;
            }
            let next: Value<Ptr<i8>> =
                Rc::new(RefCell::new({ ((*this.upgrade().deref()).bytes_).data() }));
            let to_next: Value<Ptr<i8>> = Rc::new(RefCell::new((to).clone()));
            let mut result: std_codecvt_base_result = {
                std___cpp2rust_codecvt_char__char____mbstate_t_::in_(
                    LvalueRef::bind(field_ptr!(conversion, __base)),
                    LvalueRef::bind(field_ptr!(this, state_)),
                    { ((*this.upgrade().deref()).bytes_).data() },
                    {
                        ({ ((*this.upgrade().deref()).bytes_).data() })
                            .offset((((*this.upgrade().deref()).bytes_).size()) as isize)
                    },
                    LvalueRef::bind(next.as_pointer()),
                    (to).clone(),
                    to.offset((room) as isize),
                    LvalueRef::bind(to_next.as_pointer()),
                )
            };
            if (result as i32) == (std_codecvt_base_result_noconv as i32) {
                field!(this, next_).write({
                    if ((*this.upgrade().deref()).bytes_).size() < room {
                        ((*this.upgrade().deref()).bytes_).size()
                    } else {
                        room
                    }
                });
                {
                    let mut i: usize = 0_usize;
                    'loop_: while i < field!(this, next_).read() {
                        'for_body: {
                            let __rhs =
                                (({ ((*this.upgrade().deref()).bytes_).element(i) }).read()) as i8;
                            elem!(to, i).write(__rhs);
                        }
                        i.prefix_inc();
                    }
                }
                return field!(this, next_).read();
            }
            let __rhs = (((*next.borrow()).clone()
                - ({ ((*this.upgrade().deref()).bytes_).data() })) as i64)
                as usize;
            field!(this, next_).write(__rhs);
            if { (*to_next.borrow()).clone() } != { (to).clone() } {
                return (((*to_next.borrow()).clone() - to) as i64) as usize;
            }
            if (result as i32) == (std_codecvt_base_result_error as i32) {
                {
                    temporary!(__tmp_129: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_ios_base_failure as ZeroInitialization>::zero_init(),
                            );
                            std_ios_base_failure::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(
                                    b"basic_filebuf::underflow invalid byte sequence in file",
                                ),
                                LvalueRef::bind(temporary!(
                                    __tmp_129 = Rc::new(RefCell::new({
                                        make_error_code_40(std_io_errc_stream)
                                    }))
                                )),
                            );
                            __p
                        },
                        "ios_base::failure",
                        [
                            ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }))
                            }),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                                }))
                            }),
                        ],
                    )
                };
            }
            if n == 0_usize {
                {
                    temporary!(__tmp_130: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_ios_base_failure as ZeroInitialization>::zero_init(),
                            );
                            std_ios_base_failure::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(
                                    b"basic_filebuf::underflow incomplete character in file",
                                ),
                                LvalueRef::bind(temporary!(
                                    __tmp_130 = Rc::new(RefCell::new({
                                        make_error_code_40(std_io_errc_stream)
                                    }))
                                )),
                            );
                            __p
                        },
                        "ios_base::failure",
                        [
                            ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }))
                            }),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                                }))
                            }),
                        ],
                    )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __tell_read(this: LvalueRef<Self>, state: LvalueRef<__mbstate_t>) -> i64 {
        let this = this.as_pointer();
        let state = state.as_pointer();
        let conversion: Ptr<std_codecvt_char__char____mbstate_t_> = ({
            std_basic_filebuf_char__std_char_traits_char__::__codecvt(LvalueRef::bind(this.clone()))
        })
        .const_cast();
        let mut unread: i64 = (({
            std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) - ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })) as i64;
        if {
            std___cpp2rust_codecvt_char__char____mbstate_t_::always_noconv(LvalueRef::bind(
                field_ptr!(conversion, __base),
            ))
        } {
            return (field!(this, buffer_position_).read() + (field!(this, next_).read() as i64))
                - unread;
        }
        if unread == 0_i64 {
            state.write(field!(this, state_).read());
            return field!(this, buffer_position_).read() + (field!(this, next_).read() as i64);
        }
        state.write(field!(this, read_state_).read());
        let mut read: usize = ((({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) - ({
            std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })) as i64) as usize;
        return { field!(this, buffer_position_).read() } + {
            ({
                std___cpp2rust_codecvt_char__char____mbstate_t_::length(
                    LvalueRef::bind(field_ptr!(conversion, __base)),
                    LvalueRef::bind((state).clone()),
                    { ((*this.upgrade().deref()).bytes_).data() },
                    ({ ((*this.upgrade().deref()).bytes_).data() })
                        .offset((field!(this, next_).read()) as isize),
                    if read > field!(this, kept_).read() {
                        (read).wrapping_sub(field!(this, kept_).read())
                    } else {
                        0_usize
                    },
                )
            }) as i64
        };
    }
    fn __write_pending(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        let next: Value<Ptr<i8>> = Rc::new(RefCell::new({
            std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }));
        let mut end: Ptr<i8> = {
            std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        };
        let conversion: Ptr<std_codecvt_char__char____mbstate_t_> = ({
            std_basic_filebuf_char__std_char_traits_char__::__codecvt(LvalueRef::bind(this.clone()))
        })
        .const_cast();
        let mut good: bool = true;
        'loop_: while (good) && ({ (*next.borrow()).clone() } != { (end).clone() }) {
            let bytes: Value<Box<[i8]>> =
                Rc::new(RefCell::new((0..1024).map(|_| 0_i8).collect::<Box<[i8]>>()));
            let bytes_end: Value<Ptr<i8>> = Rc::new(RefCell::new(bytes.decay()));
            let mut begin: Ptr<i8> = (*next.borrow()).clone();
            let mut result: std_codecvt_base_result = {
                std___cpp2rust_codecvt_char__char____mbstate_t_::out(
                    LvalueRef::bind(field_ptr!(conversion, __base)),
                    LvalueRef::bind(field_ptr!(this, state_)),
                    (begin).clone(),
                    (end).clone(),
                    LvalueRef::bind(next.as_pointer()),
                    bytes.decay().offset(0),
                    (bytes.decay().offset(0)).offset((1024) as isize),
                    LvalueRef::bind(bytes_end.as_pointer()),
                )
            };
            if (result as i32) == (std_codecvt_base_result_noconv as i32) {
                object!(mut copy, CxxVector<i8>, |copy| CxxVector::construct(
                    copy,
                    ()
                ));
                'loop_: while { (*next.borrow()).clone() } != { (end).clone() } {
                    'for_body: {
                        CxxVector::push_back(&mut copy, { ((*next.borrow()).read()) as i8 });
                    }
                    (*next.borrow_mut()).prefix_inc();
                }
                good = {
                    libcc2rs::c_fwrite(
                        ((copy).data()).to_any(),
                        1_usize,
                        (copy).size(),
                        field!(this, file_).cloned(),
                    )
                } == { (copy).size() };
                break;
            }
            if (result as i32) == (std_codecvt_base_result_error as i32) {
                {
                    temporary!(__tmp_131: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_ios_base_failure as ZeroInitialization>::zero_init(),
                            );
                            std_ios_base_failure::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(
                                    b"basic_filebuf::_M_convert_to_external conversion error",
                                ),
                                LvalueRef::bind(temporary!(
                                    __tmp_131 = Rc::new(RefCell::new({
                                        make_error_code_40(std_io_errc_stream)
                                    }))
                                )),
                            );
                            __p
                        },
                        "ios_base::failure",
                        [
                            ("NSt8ios_base7failureE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(__p, __base), __base)
                                }))
                            }),
                            ("St9exception", |__p| {
                                Box::new((__p).map_non_null(|__p| {
                                    field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                                }))
                            }),
                        ],
                    )
                };
            }
            let mut n: usize =
                (((*bytes_end.borrow()).clone() - (bytes.decay().offset(0))) as i64) as usize;
            good = ({
                libcc2rs::c_fwrite(
                    (bytes.decay().offset(0)).to_any(),
                    1_usize,
                    n,
                    field!(this, file_).cloned(),
                )
            } == { n })
                && ((n != 0_usize) || ({ (*next.borrow()).clone() } != { (begin).clone() }));
        }
        let mut data: Ptr<i8> = {
            std_basic_filebuf_char__std_char_traits_char__::__data(LvalueRef::bind(this.clone()))
        };
        {
            std_basic_streambuf_char__std_char_traits_char__::setp(
                LvalueRef::bind(field_ptr!(this, __base)),
                (data).clone(),
                data.offset((field!(this, buffer_size_).read()) as isize)
                    .offset(-((1) as isize)),
            )
        };
        return good;
    }
    fn __seek(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: i32,
        mut state: __mbstate_t,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let mut good: bool = true;
        if field!(this, writing_).read() {
            good = ({
                std_basic_filebuf_char__std_char_traits_char__::__write_pending(LvalueRef::bind(
                    this.clone(),
                ))
            }) && ({
                std_basic_filebuf_char__std_char_traits_char__::__unshift(LvalueRef::bind(
                    this.clone(),
                ))
            });
        }
        if (!(good))
            || (match (field!(this, file_).cloned()).with_mut(|__f| __f.seek(offset, from)) {
                -1 => -1,
                _ => 0,
            } != 0)
        {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        ({ std_basic_filebuf_char__std_char_traits_char__::__stop(LvalueRef::bind(this.clone())) });
        field!(this, state_).write(state);
        object!(
            result,
            std_fpos___mbstate_t_::constructor_2(
                (field!(this, file_).cloned()).with(|__f| __f.tell())
            )
        );
        {
            std_fpos___mbstate_t_::state_5(LvalueRef::bind(result.as_pointer()), state)
        };
        return *result.borrow();
    }
    fn __unshift(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        if {
            std___cpp2rust_codecvt_char__char____mbstate_t_::always_noconv(LvalueRef::bind(
                field_ptr!(
                    ({
                        std_basic_filebuf_char__std_char_traits_char__::__codecvt(LvalueRef::bind(
                            this.clone(),
                        ))
                    })
                    .const_cast(),
                    __base
                ),
            ))
        } {
            return true;
        }
        let bytes: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..16).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let next: Value<Ptr<i8>> = Rc::new(RefCell::new(bytes.decay().offset(0)));
        let mut result: std_codecvt_base_result = {
            std___cpp2rust_codecvt_char__char____mbstate_t_::unshift(
                LvalueRef::bind(field_ptr!(
                    ({
                        std_basic_filebuf_char__std_char_traits_char__::__codecvt(LvalueRef::bind(
                            this.clone(),
                        ))
                    })
                    .const_cast(),
                    __base
                )),
                LvalueRef::bind(field_ptr!(this, state_)),
                bytes.decay().offset(0),
                (bytes.decay().offset(0)).offset((16) as isize),
                LvalueRef::bind(next.as_pointer()),
            )
        };
        let mut n: usize = (((*next.borrow()).clone() - (bytes.decay().offset(0))) as i64) as usize;
        return ((result as i32) != (std_codecvt_base_result_error as i32))
            && ((n == 0_usize)
                || ({
                    libcc2rs::c_fwrite(
                        (bytes.decay().offset(0)).to_any(),
                        1_usize,
                        n,
                        field!(this, file_).cloned(),
                    )
                } == { n }));
    }
    fn __close(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        if (field!(this, file_).cloned()).is_null() {
            return true;
        }
        let mut good: bool = false;
        match ::libcc2rs::catch::<()>(&["..."], || {
            good = (!(field!(this, writing_).read()))
                || (({
                    std_basic_filebuf_char__std_char_traits_char__::__write_pending(
                        LvalueRef::bind(this.clone()),
                    )
                }) && ({
                    std_basic_filebuf_char__std_char_traits_char__::__unshift(LvalueRef::bind(
                        this.clone(),
                    ))
                }));
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                {
                    std_basic_filebuf_char__std_char_traits_char__::__close_file(LvalueRef::bind(
                        this.clone(),
                    ))
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        return ({
            std_basic_filebuf_char__std_char_traits_char__::__close_file(LvalueRef::bind(
                this.clone(),
            ))
        }) && (good);
    }
    fn __close_file(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        {
            std_basic_filebuf_char__std_char_traits_char__::__stop(LvalueRef::bind(this.clone()))
        };
        let mut good: bool = libcc2rs::c_fclose(field!(this, file_).cloned()) == 0;
        field!(this, file_).write(Ptr::null());
        field!(this, mode_).write((0) as std__Ios_Openmode);
        return good;
    }
}
impl Destructible for std_basic_filebuf_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_filebuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        match ::libcc2rs::catch::<()>(&["..."], || {
            {
                std_basic_filebuf_char__std_char_traits_char__::__close(LvalueRef::bind(
                    this.clone(),
                ))
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {}
            _ => unreachable!(),
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, bytes_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, chars_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(456)]
pub struct std_basic_ifstream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(136)]
    pub __base: std_basic_istream_char__std_char_traits_char__,
    #[offset(232)]
    #[byte_size(192)]
    buffer_: std_basic_filebuf_char__std_char_traits_char__,
}
impl std_basic_ifstream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ifstream_char__std_char_traits_char__>(
            c"St14basic_ifstreamIcSt11char_traitsIcEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ifstream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ifstream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ifstream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ifstream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ifstream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ifstream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_ifstream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ifstream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ifstream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ifstream_char__std_char_traits_char__ {
    pub fn constructor_2(this: Ptr<Self>, mut name: Ptr<i8>, mut mode: std__Ios_Openmode) {
        Self::constructor_2_base(this, true, name, mode)
    }
    pub fn constructor_2_base(
        this: Ptr<Self>,
        __complete: bool,
        mut name: Ptr<i8>,
        mut mode: std__Ios_Openmode,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_istream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base),
            false,
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ifstream_char__std_char_traits_char__::__VTABLE_0,
        ));
        std_basic_filebuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, buffer_));
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
        {
            std_basic_ifstream_char__std_char_traits_char__::open_12(
                LvalueRef::bind(this.clone()),
                (name).clone(),
                mode,
            )
        };
    }
    pub fn rdbuf(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_filebuf_char__std_char_traits_char__> {
        let this = this.const_cast();
        return field_ptr!(this, buffer_);
    }
    pub fn open_12(this: LvalueRef<Self>, mut name: Ptr<i8>, mut mode: std__Ios_Openmode) {
        let this = this.as_pointer();
        if ({
            std_basic_filebuf_char__std_char_traits_char__::open_9(
                LvalueRef::bind(field_ptr!(this, buffer_)),
                (name).clone(),
                { operator_bitor_51(mode, 8 as std__Ios_Openmode) },
            )
        })
        .is_null()
        {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                    4 as std__Ios_Iostate,
                )
            };
        } else {
            {
                std_basic_ios_char__std_char_traits_char__::clear(
                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                    0 as std__Ios_Iostate,
                )
            };
        }
    }
}
impl Destructible for std_basic_ifstream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ifstream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(448)]
pub struct std_basic_ofstream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(128)]
    pub __base: std_basic_ostream_char__std_char_traits_char__,
    #[offset(224)]
    #[byte_size(192)]
    buffer_: std_basic_filebuf_char__std_char_traits_char__,
}
impl std_basic_ofstream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ofstream_char__std_char_traits_char__>(
            c"St14basic_ofstreamIcSt11char_traitsIcEE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ofstream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ofstream_char__std_char_traits_char__>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_ofstream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ofstream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ofstream_char__std_char_traits_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ofstream_char__std_char_traits_char__ {
    fn delete_virtual(__p: Ptr<std_basic_ofstream_char__std_char_traits_char__>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ofstream_char__std_char_traits_char__ {
    fn destroy_virtual(this: LvalueRef<std_basic_ofstream_char__std_char_traits_char__>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ofstream_char__std_char_traits_char__ {
    pub fn constructor_2(this: Ptr<Self>, mut name: Ptr<i8>, mut mode: std__Ios_Openmode) {
        Self::constructor_2_base(this, true, name, mode)
    }
    pub fn constructor_2_base(
        this: Ptr<Self>,
        __complete: bool,
        mut name: Ptr<i8>,
        mut mode: std__Ios_Openmode,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_ostream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base),
            false,
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ofstream_char__std_char_traits_char__::__VTABLE_0,
        ));
        std_basic_filebuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, buffer_));
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
        {
            std_basic_ofstream_char__std_char_traits_char__::open_12(
                LvalueRef::bind(this.clone()),
                (name).clone(),
                mode,
            )
        };
    }
    pub fn open_12(this: LvalueRef<Self>, mut name: Ptr<i8>, mut mode: std__Ios_Openmode) {
        let this = this.as_pointer();
        if ({
            std_basic_filebuf_char__std_char_traits_char__::open_9(
                LvalueRef::bind(field_ptr!(this, buffer_)),
                (name).clone(),
                { operator_bitor_51(mode, 16 as std__Ios_Openmode) },
            )
        })
        .is_null()
        {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                    4 as std__Ios_Iostate,
                )
            };
        } else {
            {
                std_basic_ios_char__std_char_traits_char__::clear(
                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                    0 as std__Ios_Iostate,
                )
            };
        }
    }
    pub fn close(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ({
            std_basic_filebuf_char__std_char_traits_char__::close(LvalueRef::bind(field_ptr!(
                this, buffer_
            )))
        })
        .is_null()
        {
            {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                    4 as std__Ios_Iostate,
                )
            };
        }
    }
}
impl Destructible for std_basic_ofstream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ofstream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std___cpp2rust_stdio_buffer_char_ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    #[byte_size(8)]
    file_: Ptr<CFile>,
    #[offset(72)]
    last_: i32,
}
impl std___cpp2rust_stdio_buffer_char_ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std___cpp2rust_stdio_buffer_char_>(
                c"St23__cpp2rust_stdio_bufferIcE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_stdio_buffer_char_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                    offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| {
                std___cpp2rust_stdio_buffer_char_::sync(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                    ),
                ))
            },
            showmanyc: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            xsgetn: |__this, __a0, __a1| {
                std___cpp2rust_stdio_buffer_char_::xsgetn(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std___cpp2rust_stdio_buffer_char_::underflow(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                    ),
                ))
            },
            uflow: |__this| {
                std___cpp2rust_stdio_buffer_char_::uflow(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                        offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                    ),
                ))
            },
            pbackfail: |__this, __a0| {
                std___cpp2rust_stdio_buffer_char_::pbackfail(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| {
                std___cpp2rust_stdio_buffer_char_::xsputn(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std___cpp2rust_stdio_buffer_char_::overflow(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<std___cpp2rust_stdio_buffer_char_>(
                            offset_of_field!(std___cpp2rust_stdio_buffer_char_, __base),
                        ),
                    ),
                    __a0,
                )
            },
        };
    pub fn sync_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn xsgetn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsgetn_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn underflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn uflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn pbackfail_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>, __a0: i32) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn xsputn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn overflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>, __a0: i32) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_stdio_buffer_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    pub fn constructor_1(this: Ptr<Self>, mut file: Ptr<CFile>) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        field!(this, file_).write((file).clone());
        field!(this, last_).write(-1_i32);
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if libcc2rs::c_fflush(field!(this, file_).cloned()) == 0 {
            0
        } else {
            -1_i32
        };
    }
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut read: isize = (libcc2rs::c_fread(
            (chars).to_any(),
            1_usize,
            n as usize,
            field!(this, file_).cloned(),
        )) as isize;
        field!(this, last_).write(if read > 0_isize {
            ((elem!(chars, read - 1_isize).read()) as u8) as i32
        } else {
            -1_i32
        });
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut c: i32 = (field!(this, file_).cloned()).getc();
        return if c == (-1_i32) {
            -1_i32
        } else {
            (field!(this, file_).cloned()).with_mut(|__f| __f.ungetc(c))
        };
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let __rhs = (field!(this, file_).cloned()).getc();
        field!(this, last_).write(__rhs);
        return field!(this, last_).read();
    }
    fn pbackfail(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_pointer();
        let mut back: i32 = if c == (-1_i32) {
            field!(this, last_).read()
        } else {
            c
        };
        field!(this, last_).write(-1_i32);
        return if back == (-1_i32) {
            -1_i32
        } else {
            (field!(this, file_).cloned()).with_mut(|__f| __f.ungetc(back))
        };
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return (libcc2rs::c_fwrite(
            (chars).to_any(),
            1_usize,
            n as usize,
            field!(this, file_).cloned(),
        )) as isize;
    }
    fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_pointer();
        if c == (-1_i32) {
            return if libcc2rs::c_fflush(field!(this, file_).cloned()) == 0 {
                0
            } else {
                -1_i32
            };
        }
        return match (field!(this, file_).cloned()).write_stream(&[(c) as u8]) {
            1 => (c) as u8 as i32,
            _ => -1,
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_stdio_buffer_char_>>,
    ) {
        let _a0 = _a0.const_cast();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        field!(this, file_).write(field!(_a0, file_).cloned());
        field!(this, last_).write(field!(_a0, last_).read());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_stdio_buffer_char_>) {
        let _a0 = _a0.as_pointer();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        field!(this, file_).write({ (*_a0.upgrade().deref()).file_.clone() });
        field!(this, last_).write({ (*_a0.upgrade().deref()).last_ });
    }
}
thread_local!(
    pub static __cpp2rust_cin_buffer_140: Value<std___cpp2rust_stdio_buffer_char_> = {
        let __static: Value<std___cpp2rust_stdio_buffer_char_> = {
            let __v: Value<std___cpp2rust_stdio_buffer_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_stdio_buffer_char_::constructor_1(__v.as_pointer(), libcc2rs::c_stdin());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __cpp2rust_cin_buffer_140.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static __cpp2rust_cout_buffer_142: Value<std___cpp2rust_stdio_buffer_char_> = {
        let __static: Value<std___cpp2rust_stdio_buffer_char_> = {
            let __v: Value<std___cpp2rust_stdio_buffer_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_stdio_buffer_char_::constructor_1(
                __v.as_pointer(),
                libcc2rs::c_stdout(),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __cpp2rust_cout_buffer_142.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(move_assign)]
#[byte_size(264)]
pub struct std___cpp2rust_standard_input_char_ {
    #[offset(0)]
    #[byte_size(8)]
    #[not_assigned]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[not_assigned]
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(136)]
    pub __base: std_basic_istream_char__std_char_traits_char__,
}
impl std___cpp2rust_standard_input_char_ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_standard_input_char_>(
            c"St25__cpp2rust_standard_inputIcE",
        ),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std___cpp2rust_standard_input_char_,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_standard_input_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std___cpp2rust_standard_input_char_,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std___cpp2rust_standard_input_char_,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std___cpp2rust_standard_input_char_,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std___cpp2rust_standard_input_char_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_standard_input_char_>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_standard_input_char_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_standard_input_char_>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_standard_input_char_ {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
        mut output: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        Self::constructor_1_base(this, true, buffer, output)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
        mut output: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_istream_char__std_char_traits_char__::constructor_1_base(
            field_ptr!(this, __base),
            false,
            (buffer).clone(),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(&std___cpp2rust_standard_input_char_::__VTABLE_0));
        {
            std_basic_ios_char__std_char_traits_char__::tie_15(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                (output).clone(),
            )
        };
    }
}
thread_local!(
    pub static cout_144: Value<std_basic_ostream_char__std_char_traits_char__> = {
        let __static: Value<std_basic_ostream_char__std_char_traits_char__> = {
            let __v: Value<std_basic_ostream_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_ostream_char__std_char_traits_char__::constructor_1(
                __v.as_pointer(),
                field_ptr!(__cpp2rust_cout_buffer_142.with(|v| v.as_pointer()), __base),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                cout_144.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static __cpp2rust_cin_145: Value<std___cpp2rust_standard_input_char_> = {
        let __static: Value<std___cpp2rust_standard_input_char_> = {
            let __v: Value<std___cpp2rust_standard_input_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_standard_input_char_::constructor_1(
                __v.as_pointer(),
                field_ptr!(__cpp2rust_cin_buffer_140.with(|v| v.as_pointer()), __base),
                cout_144.with(|v| v.as_pointer()),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                __cpp2rust_cin_145.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static cin_146: Ptr<std_basic_istream_char__std_char_traits_char__> =
        field_ptr!(__cpp2rust_cin_145.with(|v| v.as_pointer()), __base);
);
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(120)]
pub struct std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    mode_: std__Ios_Openmode,
    #[offset(72)]
    #[byte_size(8)]
    buffer_: Ptr<i8>,
    #[offset(80)]
    size_: usize,
    #[offset(88)]
    #[byte_size(24)]
    data_: CxxVector<i8>,
    #[offset(112)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i8>,
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
            >(c"NSt7__cxx1115basic_stringbufIcSt11char_traitsIcESaIcEEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::setbuf(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), __a0,__a1,)
            },
            seekoff: |__this, __a0, __a1, __a2| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), __a0,__a1,__a2,)
            },
            seekpos: |__this, __a0, __a1| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekpos(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), __a0,__a1,)
            },
            sync: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            showmanyc: |__this| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::showmanyc(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), )
            },
            xsgetn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::underflow(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), )
            },
            uflow: |__this| {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_pointer(),
                ))
            },
            pbackfail: |__this, __a0| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::pbackfail(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), __a0,)
            },
            xsputn: |__this, __a0, __a1| {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(__this.as_pointer()),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::overflow(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base))), __a0,)
            },
        };
    pub fn underflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn showmanyc_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::showmanyc_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn pbackfail_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn overflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn setbuf_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: Ptr<i8>,
        __a1: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        std_basic_streambuf_char__std_char_traits_char__::setbuf_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
    pub fn seekoff_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekoff_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
            __a2,
        )
    }
    pub fn seekpos_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekpos_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    fn delete_virtual(
        __p: Ptr<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    fn destroy_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_2(
            this.clone(),
            { operator_bitor_51(8 as std__Ios_Openmode, 16 as std__Ios_Openmode) },
        );
    }
    pub fn constructor_2(this: Ptr<Self>, mut mode: std__Ios_Openmode) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        field!(this, mode_).write(mode);
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        CxxVector::construct(field_ptr!(this, data_), ());
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        text: LvalueRef<Const<Vec<i8>>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.const_cast();
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        field!(this, mode_).write(mode);
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        CxxVector::construct(field_ptr!(this, data_), ());
        {
            basic_string_get_allocator_147(
                field_ptr!(this, allocator_),
                LvalueRef::bind((text).clone()),
            )
        };
        {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set(
                LvalueRef::bind(this.clone()),
                text.decay(),
                { (*text.upgrade().deref()).len() - 1 },
            )
        };
    }
    pub fn str_8(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { let mut __tmp_132 = {   { std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_24 ( LvalueRef::bind(this.clone()) , ) }    };let mut __tmp_133 = {   { std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end ( LvalueRef::bind(this.clone()) , ) }    }; let mut __v = Vec::with_capacity((__tmp_133 ) + 1); (__tmp_132 ).with_slice( __tmp_133  , |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ) ;
        return;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if !({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        }) {
            return ({ char_traits_eof_96() }) as i32;
        }
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this.clone()),
            )
        });
        if ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) == ({
            std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) {
            return ({ char_traits_eof_96() }) as i32;
        }
        return ({
            char_traits_to_int_type_98(LvalueRef::bind({
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            }))
        }) as i32;
    }
    fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        if !({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        }) {
            return -1_i32 as isize;
        }
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this.clone()),
            )
        });
        return (({
            std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) - ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })) as i64 as isize;
    }
    fn pbackfail(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if ({
            std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) == ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) {
            return ({ char_traits_eof_96() }) as i32;
        }
        if {
            temporary!(__tmp_134: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_134 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32)));
                char_traits_eq_int_type_97(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_134.as_pointer()),
                )
            }
        } {
            {
                std_basic_streambuf_char__std_char_traits_char__::gbump(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    -1_i32,
                )
            };
            return ({ char_traits_not_eof_139(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        let mut same: bool = {
            temporary!(__tmp_135: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_135 = Rc::new(RefCell::new(
                        ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer()),) }) as i8
                    ))
                );
                char_traits_eq_134(
                    LvalueRef::bind(__tmp_135.as_pointer()),
                    LvalueRef::bind(
                        ({
                            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                                field_ptr!(this, __base),
                            ))
                        })
                        .offset((-1_i32) as isize),
                    ),
                )
            }
        };
        if (!(same))
            && (!({
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                    LvalueRef::bind(this.clone()),
                    16 as std__Ios_Openmode,
                )
            }))
        {
            return ({ char_traits_eof_96() }) as i32;
        }
        ({
            std_basic_streambuf_char__std_char_traits_char__::gbump(
                LvalueRef::bind(field_ptr!(this, __base)),
                -1_i32,
            )
        });
        if !(same) {
            let __rhs = ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer())) }) as i8;
            ({
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            })
            .write(__rhs);
        }
        return *c.borrow();
    }
    fn overflow(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if !({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                16 as std__Ios_Openmode,
            )
        }) {
            return ({ char_traits_eof_96() }) as i32;
        }
        if {
            temporary!(__tmp_136: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_136 = Rc::new(RefCell::new(({ char_traits_eof_96() }) as i32)));
                char_traits_eq_int_type_97(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_136.as_pointer()),
                )
            }
        } {
            return ({ char_traits_not_eof_139(LvalueRef::bind(c.as_pointer())) }) as i32;
        }
        let mut grows: bool = ({
            std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) == ({
            std_basic_streambuf_char__std_char_traits_char__::epptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        });
        if grows {
            {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                    LvalueRef::bind(this.clone()),
                )
            };
            let mut read: usize = {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    {
                        std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                    {
                        std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                )
            };
            let mut written: usize = {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    {
                        std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                    {
                        std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                )
            };
            if !((field!(this, buffer_).cloned()).is_null()) {
                CxxVector::assign_iterators(
                    (field_ptr!(this, data_)).bind_lvalue(),
                    ((Rc::new(RefCell::new(field!(this, buffer_).cloned()))).as_pointer())
                        .bind_parameter_object(),
                    ((Rc::new(RefCell::new(
                        field!(this, buffer_)
                            .cloned()
                            .offset((field!(this, size_).read()) as isize),
                    )))
                    .as_pointer())
                    .bind_parameter_object(),
                );
                field!(this, buffer_).write(Ptr::<i8>::null());
            }
            CxxVector::resize((field_ptr!(this, data_)).bind_lvalue(), {
                if ((*this.upgrade().deref()).data_).size() < 256_usize {
                    512_usize
                } else {
                    (2_usize).wrapping_mul(((*this.upgrade().deref()).data_).size())
                }
            });
            {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers ( LvalueRef::bind(this.clone()) , read , written , )
            };
        }
        let __rhs = ({ char_traits_to_char_type_100(LvalueRef::bind(c.as_pointer())) }) as i8;
        ({
            std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })
        .write(__rhs);
        {
            std_basic_streambuf_char__std_char_traits_char__::pbump(
                LvalueRef::bind(field_ptr!(this, __base)),
                1,
            )
        };
        if grows {
            {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                    LvalueRef::bind(this.clone()),
                )
            };
        }
        return *c.borrow();
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if (!((chars).is_null())) && (n >= 0_isize) {
            field!(this, buffer_).write((chars).clone());
            field!(this, size_).write(n as usize);
            {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers ( LvalueRef::bind(this.clone()) , 0_usize , 0_usize , )
            };
        }
        return field_ptr!(this, __base);
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let mut reads: bool = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                8 as std__Ios_Openmode,
            )
        };
        let mut writes: bool = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                16 as std__Ios_Openmode,
            )
        };
        if ((!(reads)) && (!(writes)))
            || ((reads)
                && (!({
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                        LvalueRef::bind(this.clone()),
                        8 as std__Ios_Openmode,
                    )
                })))
            || ((writes)
                && (!({
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                        LvalueRef::bind(this.clone()),
                        16 as std__Ios_Openmode,
                    )
                })))
            || ((reads) && (writes) && ((from as i32) == ((1 as std__Ios_Seekdir) as i32)))
        {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this.clone()),
            )
        });
        let mut base: i64 = 0_i64;
        if (from as i32) == ((2 as std__Ios_Seekdir) as i32) {
            base = field!(this, size_).read() as i64;
        } else if (from as i32) == ((1 as std__Ios_Seekdir) as i32) {
            base = if reads {
                (({
                    std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }) - ({
                    std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                })) as i64
            } else {
                (({
                    std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }) - ({
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                })) as i64
            };
        }
        let mut target: i64 = base + offset;
        if (target < 0_i64) || (target > (field!(this, size_).read() as i64)) {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), -1_i32 as i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        let mut read: usize = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                {
                    std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
                {
                    std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
            )
        };
        let mut written: usize = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                {
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
                {
                    std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
            )
        };
        {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this.clone()),
                if reads { target as usize } else { read },
                if writes { target as usize } else { written },
            )
        };
        return {
            let __v: Value<std_fpos___mbstate_t_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), target);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn seekpos(
        this: LvalueRef<Self>,
        position: std_fpos___mbstate_t_,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let position: Value<std_fpos___mbstate_t_> = Rc::new(RefCell::new(position));
        return {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff_virtual(
                LvalueRef::bind(this.clone()),
                { std_fpos___mbstate_t_::to_i64(LvalueRef::bind(position.as_pointer())) },
                0 as std__Ios_Seekdir,
                which,
            )
        };
    }
    fn __is(mut mode: std__Ios_Openmode, mut bit: std__Ios_Openmode) -> bool {
        return (({ operator_bitand_50(mode, bit) }) as i32) != (((0) as std__Ios_Openmode) as i32);
    }
    fn __has(this: LvalueRef<Const<Self>>, mut bit: std__Ios_Openmode) -> bool {
        let this = this.const_cast();
        return {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                field!(this, mode_).read(),
                bit,
            )
        };
    }
    fn __offset(mut begin: Ptr<i8>, mut next: Ptr<i8>) -> usize {
        return ((next - begin) as i64) as usize;
    }
    fn __end(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut written: usize = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                {
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
                {
                    std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                },
            )
        };
        return if written > field!(this, size_).read() {
            written
        } else {
            field!(this, size_).read()
        };
    }
    fn __update(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut end: usize = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end(
                LvalueRef::bind(this.clone()),
            )
        };
        if end != field!(this, size_).read() {
            field!(this, size_).write(end);
        }
        if {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        } {
            let mut read: usize = {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    {
                        std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                    {
                        std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    },
                )
            };
            let mut data: Ptr<i8> = {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_23(
                    LvalueRef::bind(this.clone()),
                )
            };
            {
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    data.offset((read) as isize),
                    data.offset((field!(this, size_).read()) as isize),
                )
            };
        }
    }
    fn __data_23(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return if !((field!(this, buffer_).cloned()).is_null()) {
            field!(this, buffer_).cloned()
        } else {
            { ((*this.upgrade().deref()).data_).data() }
        };
    }
    fn __data_24(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return if !((field!(this, buffer_).cloned()).is_null()) {
            field!(this, buffer_).cloned()
        } else {
            { ((*this.upgrade().deref()).data_).data() }
        };
    }
    fn __set_pointers(this: LvalueRef<Self>, mut read: usize, mut written: usize) {
        let this = this.as_pointer();
        let mut data: Ptr<i8> = {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_23(
                LvalueRef::bind(this.clone()),
            )
        };
        if {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                8 as std__Ios_Openmode,
            )
        } {
            {
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    data.offset((read) as isize),
                    data.offset((field!(this, size_).read()) as isize),
                )
            };
        }
        if {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                16 as std__Ios_Openmode,
            )
        } {
            {
                std_basic_streambuf_char__std_char_traits_char__::setp(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    {
                        data.offset(
                            (if !((field!(this, buffer_).cloned()).is_null()) {
                                field!(this, size_).read()
                            } else {
                                ((*this.upgrade().deref()).data_).size()
                            }) as isize,
                        )
                    },
                )
            };
            'loop_: while written > 0_usize {
                let mut count: i32 = if written > ((1 << 30) as usize) {
                    1 << 30
                } else {
                    written as i32
                };
                {
                    std_basic_streambuf_char__std_char_traits_char__::pbump(
                        LvalueRef::bind(field_ptr!(this, __base)),
                        count,
                    )
                };
                written = { (written).wrapping_sub(count as usize) };
            }
        }
    }
    fn __set(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        object!(data, CxxVector<i8>, |data| CxxVector::construct(
            data.clone(),
            (if n < 1_usize { 1_usize } else { n },)
        ));
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    let __rhs = elem!(chars, i).read();
                    ({ (*data.borrow()).element(i) }).write(__rhs);
                }
                i.prefix_inc();
            }
        }
        Swappable::swap(
            (field_ptr!(this, data_)).bind_lvalue(),
            (data.as_pointer()).bind_lvalue(),
        );
        field!(this, buffer_).write(Ptr::<i8>::null());
        field!(this, size_).write(n);
        {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this.clone()),
                0_usize,
                if {
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                        field!(this, mode_).read(),
                        { operator_bitor_51(2 as std__Ios_Openmode, 1 as std__Ios_Openmode) },
                    )
                } {
                    n
                } else {
                    0_usize
                },
            )
        };
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(384)]
pub struct std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(136)]
    pub __base: std_basic_istream_char__std_char_traits_char__,
    #[offset(232)]
    #[byte_size(120)]
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1119basic_istringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    fn delete_virtual(
        __p: Ptr<std_basic_istringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy_virtual(
        this: LvalueRef<std_basic_istringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        text: LvalueRef<Const<Vec<i8>>>,
        mut mode: std__Ios_Openmode,
    ) {
        Self::constructor_3_base(this, true, text, mode)
    }
    pub fn constructor_3_base(
        this: Ptr<Self>,
        __complete: bool,
        text: LvalueRef<Const<Vec<i8>>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.const_cast();
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_istream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base),
            false,
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_3(
            field_ptr!(this, buffer_),
            LvalueRef::bind((text).clone()),
            { operator_bitor_51(mode, 8 as std__Ios_Openmode) },
        );
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
    }
    pub fn rdbuf(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__> {
        let this = this.const_cast();
        return field_ptr!(this, buffer_);
    }
}
impl Destructible for std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(376)]
pub struct std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(128)]
    pub __base: std_basic_ostream_char__std_char_traits_char__,
    #[offset(224)]
    #[byte_size(120)]
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1119basic_ostringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    fn delete_virtual(
        __p: Ptr<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy_virtual(
        this: LvalueRef<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_ostream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base),
            false,
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_2(
            field_ptr!(this, buffer_),
            16 as std__Ios_Openmode,
        );
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
    }
    pub fn rdbuf(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__> {
        let this = this.const_cast();
        return field_ptr!(this, buffer_);
    }
    pub fn str_12(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_8(
                LvalueRef::bind(field_ptr!(this, buffer_)),
                __return.clone(),
            )
        };
        return;
    }
}
impl Destructible for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(640)]
pub struct std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(392)]
    pub __base: std_basic_iostream_char__std_char_traits_char__,
    #[offset(488)]
    #[byte_size(120)]
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1118basic_stringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_iostream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
                        .clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<
                std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
            >(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    fn delete_virtual(
        __p: Ptr<std_basic_stringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy_virtual(
        this: LvalueRef<std_basic_stringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        Self::constructor_1_base(this, true)
    }
    pub fn constructor_1_base(this: Ptr<Self>, __complete: bool) {
        field!(this, __vbase_ptr).write(VirtualBase::init(
            field_ptr!(this, __vbase),
            __complete,
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2(
                this.clone().with(|__s| __s.__vbase_ptr.clone()),
            );
        }
        (field_ptr!(field_ptr!(this, __base), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_iostream_char__std_char_traits_char__::constructor_2_base(
            field_ptr!(this, __base),
            false,
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_2(
            field_ptr!(this, buffer_),
            { operator_bitor_51(8 as std__Ios_Openmode, 16 as std__Ios_Openmode) },
        );
        {
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(field!(this, __vbase_ptr).cloned()),
                field_ptr!(field_ptr!(this, buffer_), __base),
            )
        };
    }
    pub fn str_12(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_8(
                LvalueRef::bind(field_ptr!(this, buffer_)),
                __return.clone(),
            )
        };
        return;
    }
}
impl Destructible for std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(
            &std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, buffer_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __vbase)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct CoutRedirect {
    #[offset(0)]
    #[byte_size(8)]
    pub old: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
}
impl CoutRedirect {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut b: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        field!(this, old).write({
            std_basic_ios_char__std_char_traits_char__::rdbuf_17(
                LvalueRef::bind({ (*cout_144.with(Value::clone).borrow()).__vbase_ptr.clone() }),
                (b).clone(),
            )
        });
    }
}
impl Destructible for CoutRedirect {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_ios_char__std_char_traits_char__::rdbuf_17(
                LvalueRef::bind({ (*cout_144.with(Value::clone).borrow()).__vbase_ptr.clone() }),
                field!(this, old).cloned(),
            )
        };
    }
}
pub fn say_148(mut n: i32) {
    std_basic_ostream_char__std_char_traits_char__::operator_shl_3(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
                    LvalueRef::bind(
                        ({
                            operator_shl_130(
                                LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                                Ptr::<i8>::from_string_literal(b"said "),
                            )
                        })
                        .as_pointer(),
                    ),
                    n,
                )
            })
            .as_pointer(),
        ),
        FnPtr::<
            fn(
                LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
            ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
        >::new(endl_133),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        object!(
            o,
            std_basic_ofstream_char__std_char_traits_char__::constructor_2(
                Ptr::<i8>::from_string_literal(b"/tmp/n1.txt"),
                16 as std__Ios_Openmode
            )
        );
        operator_shl_130(
            LvalueRef::bind(field_ptr!(o.as_pointer(), __base)),
            Ptr::<i8>::from_string_literal(b"hello world\nline two\n"),
        );
    }
    object!(
        in_,
        std_basic_ifstream_char__std_char_traits_char__::constructor_2(
            Ptr::<i8>::from_string_literal(b"/tmp/n1.txt"),
            8 as std__Ios_Openmode
        )
    );
    object!(all, Vec<i8>, |all| {
        temporary!(__tmp_137: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_137 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_149(
                all.clone(),
                {
                    let __v: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(in_.as_pointer(), __base)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
                LvalueRef::bind(__tmp_137.as_pointer()),
            )
        }
    });
    operator_shl_129(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(
                        ({
                            std_basic_ostream_char__std_char_traits_char__::operator_shl_12(
                                LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                                { ((*all.borrow()).len() - 1) as u64 },
                            )
                        })
                        .as_pointer(),
                    ),
                    {
                        std_basic_ios_char__std_char_traits_char__::eof(LvalueRef::bind({
                            (*in_.borrow()).__vbase_ptr.clone()
                        }))
                    },
                )
            })
            .as_pointer(),
        ),
        '\n' as i8,
    );
    {
        std_basic_ios_char__std_char_traits_char__::clear(
            LvalueRef::bind({ (*in_.borrow()).__vbase_ptr.clone() }),
            0 as std__Ios_Iostate,
        )
    };
    {
        std_basic_istream_char__std_char_traits_char__::seekg_37(
            LvalueRef::bind(field_ptr!(in_.as_pointer(), __base)),
            {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), 0_i64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        )
    };
    object!(
        ss,
        std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    std_basic_ostream_char__std_char_traits_char__::operator_shl_20(
        LvalueRef::bind(field_ptr!(field_ptr!(ss.as_pointer(), __base), __base_1)),
        ({
            std_basic_ifstream_char__std_char_traits_char__::rdbuf(LvalueRef::bind(
                in_.as_pointer(),
            ))
        })
        .map_non_null(|__p| field_ptr!(__p, __base)),
    );
    {
        temporary!(__tmp_138: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_138, {
                std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::str_12(
                    LvalueRef::bind(ss.as_pointer()),
                    __tmp_138.as_pointer(),
                )
            });
            operator_shl_132(
                LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                LvalueRef::bind(__tmp_138.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_139: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_140: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_139 = Rc::new(RefCell::new(RandomAccessIterator::Vec(all.decay()))));
            temporary!(
                __tmp_140 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (all.decay()).to_last()
                )))
            );
            copy_150(
                ParameterObject::bind(__tmp_139.as_pointer()),
                ParameterObject::bind(__tmp_140.as_pointer()),
                {
                    let __v: Value<std_ostreambuf_iterator_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        __v.as_pointer(),
                        LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    object!(
        is,
        std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        |is| {
            temporary!(__tmp_141: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(
                is.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_141 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a b c")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                8 as std__Ios_Openmode,
            )
        }
    );
    object!(v, CxxVector<i8>, |v| CxxVector::construct(v.clone(), ()));
    {
        copy_151(
            {
                let __v: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                    __v.as_pointer(),
                    LvalueRef::bind(field_ptr!(is.as_pointer(), __base)),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
            { back_inserter_0(LvalueRef::bind(v.as_pointer())) },
        )
    };
    operator_shl_129(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_12(
                    LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                    { ((*v.borrow()).size()) as u64 },
                )
            })
            .as_pointer(),
        ),
        '\n' as i8,
    );
    object!(w, CxxVector<i8>, |w| {
        temporary!(__tmp_142: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_142 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            vector_construct_values_152(
                w.clone(),
                {
                    let __v: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        __v.as_pointer(),
                        LvalueRef::bind(field_ptr!(field_ptr!(ss.as_pointer(), __base), __base)),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
                LvalueRef::bind(__tmp_142.as_pointer()),
            )
        }
    });
    operator_shl_129(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_12(
                    LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                    { ((*w.borrow()).size()) as u64 },
                )
            })
            .as_pointer(),
        ),
        '\n' as i8,
    );
    object!(
        cap,
        std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    {
        object!(r, CoutRedirect::constructor_1((  { std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::rdbuf ( LvalueRef::bind(cap .as_pointer() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ));
        {
            say_148(3)
        };
        std_basic_ostream_char__std_char_traits_char__ :: operator_shl_5 ( LvalueRef::bind((  { std_basic_ostream_char__std_char_traits_char__ :: operator_shl_9 ( LvalueRef::bind((  { std_basic_ostream_char__std_char_traits_char__ :: operator_shl_5 ( LvalueRef::bind(cout_144.with(|v| v.as_pointer()) ) , FnPtr::<fn(LvalueRef<std_ios_base >,) -> LvalueRef<std_ios_base >>::new(hex_95) , ) }   ).as_pointer() ) , 255 , ) }   ).as_pointer() ) , FnPtr::<fn(LvalueRef<std_ios_base >,) -> LvalueRef<std_ios_base >>::new(dec_94) , ) ;
    }
    {
        temporary!(__tmp_143: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        operator_shl_130 ( LvalueRef ::bind ( (  { let _out: Ptr< std_basic_ostream_char__std_char_traits_char__ >  = (  { operator_shl_130 ( LvalueRef ::bind ( cout_144.with(|v| v.as_pointer()) ) , Ptr::<i8 >::from_string_literal(b"[" ) , ) }   ).as_pointer() ; temporary!(__tmp_143,   { std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_12 ( LvalueRef::bind(cap .as_pointer() ) , __tmp_143.as_pointer() , ) }   ); operator_shl_132 ( LvalueRef ::bind ( _out ) , LvalueRef ::bind ( __tmp_143.as_pointer() ) , ) }   ).as_pointer() ) , Ptr::<i8 >::from_string_literal(b"]\n" ) , )
    };
    object!(
        input,
        std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        |input| {
            temporary!(__tmp_144: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(
                input.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_144 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"7 8 word\nrest of line\n"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                8 as std__Ios_Openmode,
            )
        }
    );
    let mut old: Ptr<std_basic_streambuf_char__std_char_traits_char__> = {
        std_basic_ios_char__std_char_traits_char__::rdbuf_17(
            LvalueRef::bind(field!(cin_146.with(Ptr::clone), __vbase_ptr).cloned()),
            ({
                std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::rdbuf(
                    LvalueRef::bind(input.as_pointer()),
                )
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        )
    };
    let a: Value<i32> = Rc::new(RefCell::new(0_i32));
    let b: Value<i32> = Rc::new(RefCell::new(0_i32));
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    operator_shr_135(
        LvalueRef::bind(
            ({
                std_basic_istream_char__std_char_traits_char__::operator_shr_9(
                    LvalueRef::bind(
                        ({
                            std_basic_istream_char__std_char_traits_char__::operator_shr_9(
                                LvalueRef::bind((cin_146.with(Ptr::clone)).clone()),
                                LvalueRef::bind(a.as_pointer()),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(b.as_pointer()),
                )
            })
            .as_pointer(),
        ),
        LvalueRef::bind(s.as_pointer()),
    );
    {
        std_basic_istream_char__std_char_traits_char__::ignore(
            LvalueRef::bind((cin_146.with(Ptr::clone)).clone()),
            1_isize,
            -1 as i32,
        )
    };
    let l: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_l = DestroyGuard::new(&l);
    {
        getline_136(
            LvalueRef::bind((cin_146.with(Ptr::clone)).clone()),
            LvalueRef::bind(l.as_pointer()),
        )
    };
    {
        let __chain0: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
            operator_shl_129(
                LvalueRef::bind(
                    ({
                        operator_shl_132(
                            LvalueRef::bind(
                                ({
                                    std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
                                        LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                                        { (*a.borrow()) + (*b.borrow()) },
                                    )
                                })
                                .as_pointer(),
                            ),
                            LvalueRef::bind(s.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ),
                '|' as i8,
            )
        })
        .as_pointer();
        let __chain1: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
            std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                LvalueRef::bind(
                    ({
                        operator_shl_129(
                            LvalueRef::bind(
                                ({
                                    operator_shl_132(
                                        LvalueRef::bind((__chain0).clone()),
                                        LvalueRef::bind(l.as_pointer()),
                                    )
                                })
                                .as_pointer(),
                            ),
                            '|' as i8,
                        )
                    })
                    .as_pointer(),
                ),
                {
                    std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                        field!(cin_146.with(Ptr::clone), __vbase_ptr).cloned(),
                    ))
                },
            )
        })
        .as_pointer();
        operator_shl_129(LvalueRef::bind((__chain1).clone()), '\n' as i8);
    }
    ({
        std_basic_istream_char__std_char_traits_char__::get_21(LvalueRef::bind(
            (cin_146.with(Ptr::clone)).clone(),
        ))
    });
    operator_shl_129(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                    {
                        std_basic_ios_char__std_char_traits_char__::eof(LvalueRef::bind(
                            field!(cin_146.with(Ptr::clone), __vbase_ptr).cloned(),
                        ))
                    },
                )
            })
            .as_pointer(),
        ),
        '\n' as i8,
    );
    {
        std_basic_ios_char__std_char_traits_char__::rdbuf_17(
            LvalueRef::bind(field!(cin_146.with(Ptr::clone), __vbase_ptr).cloned()),
            (old).clone(),
        )
    };
    operator_shl_129(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                    {
                        std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                            field!(cin_146.with(Ptr::clone), __vbase_ptr).cloned(),
                        ))
                    },
                )
            })
            .as_pointer(),
        ),
        '\n' as i8,
    );
    object!(
        sb,
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    object!(
        os,
        std_basic_ostream_char__std_char_traits_char__::constructor_1(field_ptr!(
            sb.as_pointer(),
            __base
        ))
    );
    std_basic_ostream_char__std_char_traits_char__::operator_shl_16(
        LvalueRef::bind(
            ({
                operator_shl_130(
                    LvalueRef::bind(os.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"to buf "),
                )
            })
            .as_pointer(),
        ),
        1.5_f64,
    );
    {
        temporary!(__tmp_145: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        operator_shl_129 ( LvalueRef ::bind ( (  { temporary!(__tmp_145,   { std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_8 ( LvalueRef::bind(sb .as_pointer() ) , __tmp_145.as_pointer() , ) }   ); operator_shl_132 ( LvalueRef ::bind ( cout_144.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( __tmp_145.as_pointer() ) , ) }   ).as_pointer() ) ,   '\n' as i8   , )
    };
    let mut p: Ptr<std_basic_streambuf_char__std_char_traits_char__> = {
        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind({
            (*os.borrow()).__vbase_ptr.clone()
        }))
    };
    {
        let __chain0: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
            operator_shl_129(
                LvalueRef::bind(
                    ({
                        operator_shl_129(
                            LvalueRef::bind(
                                ({
                                    std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                                        LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                                        { (p).clone() } == { field_ptr!(sb.as_pointer(), __base) },
                                    )
                                })
                                .as_pointer(),
                            ),
                            ({
                                std_basic_streambuf_char__std_char_traits_char__::sgetc(
                                    LvalueRef::bind((p).clone()),
                                )
                            }) as i8,
                        )
                    })
                    .as_pointer(),
                ),
                ({
                    std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                        (p).clone(),
                    ))
                }) as i8,
            )
        })
        .as_pointer();
        operator_shl_129(
            LvalueRef::bind(
                ({
                    std_basic_ostream_char__std_char_traits_char__::operator_shl_11(
                        LvalueRef::bind(
                            ({
                                operator_shl_129(
                                    LvalueRef::bind((__chain0).clone()),
                                    ({
                                        std_basic_streambuf_char__std_char_traits_char__::snextc(
                                            LvalueRef::bind((p).clone()),
                                        )
                                    }) as i8,
                                )
                            })
                            .as_pointer(),
                        ),
                        ({
                            std_basic_streambuf_char__std_char_traits_char__::in_avail(
                                LvalueRef::bind((p).clone()),
                            )
                        }) as i64,
                    )
                })
                .as_pointer(),
            ),
            '\n' as i8,
        );
    }
    ({
        std_basic_streambuf_char__std_char_traits_char__::sputn(
            LvalueRef::bind((p).clone()),
            Ptr::<i8>::from_string_literal(b"xyz"),
            3_isize,
        )
    });
    {
        std_basic_streambuf_char__std_char_traits_char__::sputc(
            LvalueRef::bind((p).clone()),
            '!' as i8,
        )
    };
    {
        temporary!(__tmp_146: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        operator_shl_129 ( LvalueRef ::bind ( (  { temporary!(__tmp_146,   { std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_8 ( LvalueRef::bind(sb .as_pointer() ) , __tmp_146.as_pointer() , ) }   ); operator_shl_132 ( LvalueRef ::bind ( cout_144.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( __tmp_146.as_pointer() ) , ) }   ).as_pointer() ) ,   '\n' as i8   , )
    };
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..4).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        temporary!(__tmp_147: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        operator_shl_129(
            LvalueRef::bind(
                ({
                    operator_shl_129(
                        LvalueRef::bind(
                            ({
                                let _out: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
                                    std_basic_ostream_char__std_char_traits_char__::operator_shl_11(
                                        LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                                        ({
                                            std_basic_streambuf_char__std_char_traits_char__::sgetn(
                                                LvalueRef::bind((p).clone()),
                                                buf.decay(),
                                                3_isize,
                                            )
                                        }) as i64,
                                    )
                                })
                                .as_pointer();
                                temporary!(
                                    __tmp_147 = Rc::new(RefCell::new({
                                        let mut __v = Vec::with_capacity((3_usize) + 1);
                                        (buf.decay())
                                            .with_slice(3_usize, |__s| __v.extend_from_slice(__s));
                                        __v.push(0);
                                        __v
                                    }))
                                );
                                operator_shl_132(
                                    LvalueRef::bind(_out),
                                    LvalueRef::bind(__tmp_147.as_pointer()),
                                )
                            })
                            .as_pointer(),
                        ),
                        ({
                            std_basic_streambuf_char__std_char_traits_char__::sungetc(
                                LvalueRef::bind((p).clone()),
                            )
                        }) as i8,
                    )
                })
                .as_pointer(),
            ),
            '\n' as i8,
        )
    };
    object!(
        none,
        std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    object!(
        empty,
        std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        |empty| {
            temporary!(__tmp_148: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(
                empty.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_148 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                8 as std__Ios_Openmode,
            )
        }
    );
    std_basic_ostream_char__std_char_traits_char__::operator_shl_20(
        LvalueRef::bind(field_ptr!(none.as_pointer(), __base)),
        ({
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::rdbuf(
                LvalueRef::bind(empty.as_pointer()),
            )
        })
        .map_non_null(|__p| field_ptr!(__p, __base)),
    );
    operator_shl_129(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                    {
                        std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind({
                            (*none.borrow()).__vbase_ptr.clone()
                        }))
                    },
                )
            })
            .as_pointer(),
        ),
        '\n' as i8,
    );
    object!(
        f,
        std_basic_ofstream_char__std_char_traits_char__::constructor_2(
            Ptr::<i8>::from_string_literal(b"/tmp/n1b.txt"),
            16 as std__Ios_Openmode
        )
    );
    let out: Ptr<std_basic_ostream_char__std_char_traits_char__> =
        field_ptr!(f.as_pointer(), __base);
    {
        temporary!(__tmp_149: Value<std_basic_ifstream_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_basic_ostream_char__std_char_traits_char__::operator_shl_20(
            LvalueRef::bind((out).clone()),
            ({
                std_basic_ifstream_char__std_char_traits_char__::rdbuf(LvalueRef::bind(temporary!(
                    __tmp_149,
                    std_basic_ifstream_char__std_char_traits_char__::constructor_2(
                        __tmp_149.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"/tmp/n1.txt"),
                        8 as std__Ios_Openmode
                    )
                )))
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        )
    };
    {
        std_basic_ofstream_char__std_char_traits_char__::close(LvalueRef::bind(f.as_pointer()))
    };
    object!(
        back,
        std_basic_ifstream_char__std_char_traits_char__::constructor_2(
            Ptr::<i8>::from_string_literal(b"/tmp/n1b.txt"),
            8 as std__Ios_Openmode
        )
    );
    let line: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_line = DestroyGuard::new(&line);
    'loop_: while {
        std_basic_ios_char__std_char_traits_char__::to_bool(LvalueRef::bind(
            field!(
                ({
                    getline_136(
                        LvalueRef::bind(field_ptr!(back.as_pointer(), __base)),
                        LvalueRef::bind(line.as_pointer()),
                    )
                })
                .as_pointer(),
                __vbase_ptr
            )
            .cloned(),
        ))
    } {
        operator_shl_129(
            LvalueRef::bind(
                ({
                    operator_shl_132(
                        LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
                        LvalueRef::bind(line.as_pointer()),
                    )
                })
                .as_pointer(),
            ),
            ';' as i8,
        );
    }
    operator_shl_129(
        LvalueRef::bind(cout_144.with(|v| v.as_pointer())),
        '\n' as i8,
    );
    match (Ptr::<i8>::from_string_literal(b"/tmp/n1.txt")).with_c_os_str(|__path| {
        ::std::fs::remove_file(__path).or_else(|_| ::std::fs::remove_dir(__path))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"/tmp/n1b.txt")).with_c_os_str(|__path| {
        ::std::fs::remove_file(__path).or_else(|_| ::std::fs::remove_dir(__path))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    };
    0
}
pub fn copy_150(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    out: std_ostreambuf_iterator_char__std_char_traits_char__,
) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out: Value<std_ostreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(out));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            std_ostreambuf_iterator_char__std_char_traits_char__::operator_assign_3(
                LvalueRef::bind(
                    ({
                        std_ostreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(out.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ),
                (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read(),
            );
            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(LvalueRef::bind(
                out.as_pointer(),
            ));
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
pub fn copy_151(
    first: std_istreambuf_iterator_char__std_char_traits_char__,
    last: std_istreambuf_iterator_char__std_char_traits_char__,
    out: std_back_insert_iterator_std_vector_char__std_allocator_char___,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let first: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(first));
    let last: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(last));
    let out: Value<std_back_insert_iterator_std_vector_char__std_allocator_char___> =
        Rc::new(RefCell::new(out));
    'loop_: while {
        operator_ne_102(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                temporary!(__tmp_150: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_150 = Rc::new(RefCell::new({
                            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                                LvalueRef::bind(first.as_pointer()),
                            )
                        }))
                    );
                    std_back_insert_iterator_std_vector_char__std_allocator_char___ :: operator_assign_3 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_char__std_allocator_char___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( __tmp_150.as_pointer() ) , )
                }
            };
            std_back_insert_iterator_std_vector_char__std_allocator_char___::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    return (*out.borrow()).clone();
}
pub fn allocator_allocate_153(
    self_: LvalueRef<CxxAllocator<i8>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i8> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i8> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_154(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_locale_facet> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std___cpp2rust_locale_facet> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_155(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_156(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_157(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_158(_a0: LvalueRef<Const<CxxAllocator<i8>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i8>() as u64) as usize;
}
pub fn allocator_max_size_159(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(16usize as u64)
        as usize;
}
pub fn allocator_max_size_160(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_161(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_162(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_163(
    _a0: LvalueRef<CxxAllocator<i8>>,
    mut object: Ptr<i8>,
    args: LvalueRef<i8>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_164(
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
pub fn allocator_construct_165(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: Ptr<std___cpp2rust_locale_facet>,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std___cpp2rust_locale_facet>();
        (__p.clone()).write(<std___cpp2rust_locale_facet>::default());
        __p
    };
}
pub fn allocator_construct_166(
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
pub fn allocator_construct_167(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: Ptr<std___cpp2rust_locale_facet>,
    args: LvalueRef<Const<std___cpp2rust_locale_facet>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std___cpp2rust_locale_facet>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_168(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: Ptr<std___cpp2rust_locale_facet>,
    args: RvalueRef<std___cpp2rust_locale_facet>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std___cpp2rust_locale_facet>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_169(_a0: LvalueRef<CxxAllocator<i8>>, mut object: Ptr<i8>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(0_i8);
        __p
    };
}
pub fn allocator_construct_170(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_construct_171(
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
pub fn allocator_construct_172(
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
pub fn allocator_construct_173(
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
pub fn allocator_destroy_174(_a0: LvalueRef<CxxAllocator<i8>>, mut object: Ptr<i8>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_175(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: Ptr<std___cpp2rust_locale_facet>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_176(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_177(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_178(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_179(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_180(
    _a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn basic_string_construct_123(
    __return: Ptr<Vec<i8>>,
    first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let first: Value<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > = Rc::new(RefCell::new(last));
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while {
        operator_ne_1(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                let mut __tmp_151 = {
                    (  { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer().read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_151);
                    (*__b0).push(0)
                })
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_construct_149(
    __return: Ptr<Vec<i8>>,
    first: std_istreambuf_iterator_char__std_char_traits_char__,
    last: std_istreambuf_iterator_char__std_char_traits_char__,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let first: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(first));
    let last: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(last));
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while {
        operator_ne_102(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                let mut __tmp_152 = {
                    {
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(first.as_pointer()),
                        )
                    }
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_152);
                    (*__b0).push(0)
                })
            };
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_rbegin_124(
    self_: LvalueRef<Vec<i8>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_153: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_153 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay()).to_last()) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_rend_125(
    self_: LvalueRef<Vec<i8>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_154: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_154 = Rc::new(RefCell::new(RandomAccessIterator::Vec( self_ .decay() ) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_insert_128(
    __return: Ptr<RandomAccessIterator<i8>>,
    self_: LvalueRef<Vec<i8>>,
    position: ParameterObject<RandomAccessIterator<i8>>,
    mut c: i8,
) {
    let position = position.as_pointer();
    let self_ = self_.as_pointer();
    let mut pos: usize = {
        temporary!(__tmp_156: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_156 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
        ),)
        {
            (__tmp_155,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((position).clone()).bind_lvalue_const(),
                    ((__tmp_155).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }) as usize
    };
    {
        let mut __tmp_157 = {
            vec![c; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>()
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars(pos, (__tmp_157).chars()));
    };
    {
        temporary!(__tmp_158: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(pos as isize));
            Addition::addition(
                __return.clone(),
                (temporary!(
                    __tmp_158 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn basic_string_operator_EqualEqual_18(mut a: Ptr<i8>, b: LvalueRef<Const<Vec<i8>>>) -> bool {
    let b = b.const_cast();
    return 0 == (*b.upgrade().deref()).compare_chars(&(a).to_c_bytes()) as i32;
}
pub fn basic_string_get_allocator_147(
    __return: Ptr<CxxAllocator<i8>>,
    _a0: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.const_cast();
    __return.write(CxxAllocator::zero_init());
    return;
}
pub fn char_traits_eq_134(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_length_131(mut chars: Ptr<i8>) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((elem!(chars, n).read()) as i32) != (0_i8 as i32) {
        n.prefix_inc();
    }
    return n;
}
pub fn char_traits_copy_99(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) -> Ptr<i8> {
    {
        let mut i: usize = 0_usize;
        'loop_: while i < n {
            'for_body: {
                elem!(to, i).write(elem!(from, i).read());
            }
            i.prefix_inc();
        }
    }
    return to;
}
pub fn char_traits_eof_96() -> i32 {
    return -1_i32 as i32;
}
pub fn char_traits_to_int_type_98(c: LvalueRef<Const<i8>>) -> i32 {
    let c = c.const_cast();
    {
        return ((c.read()) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_to_char_type_100(c: LvalueRef<Const<i32>>) -> i8 {
    let c = c.const_cast();
    return (c.read()) as i8;
}
pub fn char_traits_eq_int_type_97(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_not_eof_139(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.const_cast();
    return if (c.read()) == (-1_i32 as i32) {
        0
    } else {
        c.read()
    };
}
pub fn vector_reserve_range_181(
    _a0: LvalueRef<CxxVector<i8>>,
    _a1: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    _a2: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.const_cast();
    let _a2 = _a2.const_cast();
    let _a3: Value<InputIteratorTag> = Rc::new(RefCell::new(_a3));
}
pub fn vector_construct_values_152(
    __return: Ptr<CxxVector<i8>>,
    first: std_istreambuf_iterator_char__std_char_traits_char__,
    last: std_istreambuf_iterator_char__std_char_traits_char__,
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let allocator = allocator.const_cast();
    let first: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(first));
    let last: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(last));
    object!(result, CxxVector<i8>, |result| CxxVector::construct(
        result.clone(),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    {
        vector_reserve_range_181(
            LvalueRef::bind(result.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
            InputIteratorTag,
        )
    };
    'loop_: while {
        operator_ne_102(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            CxxVector::emplace_back((result.as_pointer()).bind_lvalue(), {
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(first.as_pointer()),
                )
            });
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    CxxVector::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Swappable for std_istreambuf_iterator_char__std_char_traits_char__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type IndirectionResult = i8;
    fn indirection(a: LvalueRef<Const<Self>>) -> i8 {
        let a = a.const_cast();
        { Self::operator_deref(LvalueRef::bind((a).clone())) }
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PostfixIncrementResult = std_istreambuf_iterator_char____proxy;
    fn postfix_increment(__return: Ptr<std_istreambuf_iterator_char____proxy>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<()> for std___cpp2rust_locale_facet {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_locale_facet {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_locale_facet {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_istreambuf_iterator_char__std_char_traits_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_eq_101(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_ne_102(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl MoveAssignable for std_basic_filebuf_char__std_char_traits_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_basic_filebuf_char__std_char_traits_char__::move_assign is never defined")
    }
}
impl MoveAssignable for std_basic_ifstream_char__std_char_traits_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_ifstream_char__std_char_traits_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_iostream_char__std_char_traits_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_char__std_char_traits_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_ofstream_char__std_char_traits_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_ofstream_char__std_char_traits_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = none_7.with(|_| ());
    let _ = ctype_8.with(|_| ());
    let _ = numeric_9.with(|_| ());
    let _ = collate_10.with(|_| ());
    let _ = time_11.with(|_| ());
    let _ = monetary_12.with(|_| ());
    let _ = messages_13.with(|_| ());
    let _ = all_14.with(|_| ());
    let _ = id_31.with(|_| ());
    let _ = boolalpha_60.with(|_| ());
    let _ = dec_61.with(|_| ());
    let _ = fixed_62.with(|_| ());
    let _ = hex_63.with(|_| ());
    let _ = internal_64.with(|_| ());
    let _ = left_65.with(|_| ());
    let _ = oct_66.with(|_| ());
    let _ = right_67.with(|_| ());
    let _ = scientific_68.with(|_| ());
    let _ = showbase_69.with(|_| ());
    let _ = showpoint_70.with(|_| ());
    let _ = showpos_71.with(|_| ());
    let _ = skipws_72.with(|_| ());
    let _ = unitbuf_73.with(|_| ());
    let _ = uppercase_74.with(|_| ());
    let _ = adjustfield_75.with(|_| ());
    let _ = basefield_76.with(|_| ());
    let _ = floatfield_77.with(|_| ());
    let _ = badbit_78.with(|_| ());
    let _ = eofbit_79.with(|_| ());
    let _ = failbit_80.with(|_| ());
    let _ = goodbit_81.with(|_| ());
    let _ = app_82.with(|_| ());
    let _ = ate_83.with(|_| ());
    let _ = binary_84.with(|_| ());
    let _ = in_85.with(|_| ());
    let _ = out_86.with(|_| ());
    let _ = trunc_87.with(|_| ());
    let _ = __noreplace_88.with(|_| ());
    let _ = beg_89.with(|_| ());
    let _ = cur_90.with(|_| ());
    let _ = end_91.with(|_| ());
    let _ = upper_103.with(|_| ());
    let _ = lower_104.with(|_| ());
    let _ = alpha_105.with(|_| ());
    let _ = digit_106.with(|_| ());
    let _ = xdigit_107.with(|_| ());
    let _ = space_108.with(|_| ());
    let _ = print_109.with(|_| ());
    let _ = graph_110.with(|_| ());
    let _ = cntrl_111.with(|_| ());
    let _ = punct_112.with(|_| ());
    let _ = alnum_113.with(|_| ());
    let _ = blank_114.with(|_| ());
    let _ = table_size_115.with(|_| ());
    let _ = id_25.with(|_| ());
    let _ = id_29.with(|_| ());
    let _ = id_27.with(|_| ());
    let _ = id_33.with(|_| ());
    let _ = __size_138.with(|_| ());
    let _ = __cpp2rust_cin_buffer_140.with(|_| ());
    let _ = __cpp2rust_cout_buffer_142.with(|_| ());
    let _ = cout_144.with(|_| ());
    let _ = __cpp2rust_cin_145.with(|_| ());
    let _ = cin_146.with(|_| ());
}
