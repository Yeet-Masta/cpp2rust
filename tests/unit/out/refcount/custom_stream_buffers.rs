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
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i8>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i8>>) {
        let base = base.as_pointer();
        Constructor::construct(
            (field_ptr!(this, base_)),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        Constructor::construct(
            (__return.clone()),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i8> {
        let this = this.const_cast();
        object!(position, (RandomAccessIterator<i8>), |position| {
            Constructor::construct(
                (position.clone()),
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
pub fn operator_ne_0(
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
        NotEqualComparable::is_not_equal((temporary!(__tmp_0, ( { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_1, ( { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_sub_1(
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
            temporary!(
                __tmp_3,
                ({
                    std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , )
                })
            ),
            temporary!(
                __tmp_5,
                ({
                    std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((a ).clone()) , __tmp_5.as_pointer() , )
                })
            ),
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
#[byte_size(8)]
pub struct __mbstate_t {
    #[offset(0)]
    pub __count: i32,
    #[offset(4)]
    pub __value: u32,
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
        return this.with(|__s| __s.offset_);
    }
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_bad_cast {
    fn upcast(__p: Ptr<std_bad_cast>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_cast> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_cast> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_cast>(offset_of_field!(std_bad_cast, __base))
        })
    }
}
impl Polymorphic for std_bad_cast {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_cast>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
libcc2rs::shared_static!(
    pub static none_2: Value<i32> = Rc::new(RefCell::new(0));
);
libcc2rs::shared_static!(
    pub static ctype_3: Value<i32> = Rc::new(RefCell::new(1));
);
libcc2rs::shared_static!(
    pub static numeric_4: Value<i32> = Rc::new(RefCell::new((1 << 1)));
);
libcc2rs::shared_static!(
    pub static collate_5: Value<i32> = Rc::new(RefCell::new((1 << 2)));
);
libcc2rs::shared_static!(
    pub static time_6: Value<i32> = Rc::new(RefCell::new((1 << 3)));
);
libcc2rs::shared_static!(
    pub static monetary_7: Value<i32> = Rc::new(RefCell::new((1 << 4)));
);
libcc2rs::shared_static!(
    pub static messages_8: Value<i32> = Rc::new(RefCell::new((1 << 5)));
);
libcc2rs::shared_static!(
    pub static all_9: Value<i32> = Rc::new(RefCell::new(((1 << 6) - 1)));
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
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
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
    };
}
impl Polymorphic for std_locale_facet {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_locale_facet>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        field!(this, references_).write((if (references != 0_usize) { 1 } else { 0 } as usize));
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
        if (this.with(|__s| __s.index_) == 0_usize) {
            field!(this, index_)
                .write({ (*(*last_10.with(Value::clone).borrow_mut()).prefix_inc()) });
        }
        return this.with(|__s| __s.index_);
    }
    pub fn __get_category(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.category_);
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
        field!(this, impl__).write(
            ({ __cpp2rust_global_locale_11() })
                .as_pointer()
                .with(|__s| __s.impl__.clone()),
        );
        field!(this.with(|__s| __s.impl__.clone()), references).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_locale>>) {
        let other = other.const_cast();
        field!(this, impl__).write(other.with(|__s| __s.impl__.clone()));
        field!(this.with(|__s| __s.impl__.clone()), references).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_3(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, impl__).write(({ std___cpp2rust_locale_impl::make((name).clone()) }));
    }
    pub fn constructor_4(this: Ptr<Self>, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        std_locale::constructor_3(this.clone(), (name.decay()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_locale>>,
        mut name: Ptr<i8>,
        mut categories: i32,
    ) {
        let other = other.const_cast();
        field!(this, impl__).write(Ptr::<std___cpp2rust_locale_impl>::null());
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
            (name.decay()),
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
                LvalueRef::bind(other.with(|__s| __s.impl__.clone())),
            );
            __p
        });
        ({
            std___cpp2rust_locale_impl::replace(
                LvalueRef::bind(this.with(|__s| __s.impl__.clone())),
                LvalueRef::bind(one.with(|__s| __s.impl__.clone())),
                categories,
            )
        });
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
pub fn __cpp2rust_is_classic_12(name: LvalueRef<Const<Vec<i8>>>) -> bool {
    let name = name.const_cast();
    return ((Ptr::<i8>::from_string_literal(b"C")).with_c_str(|__s| {
        (*name.upgrade().deref())[..(*name.upgrade().deref()).len().saturating_sub(1)] == *__s
    })) || ((Ptr::<i8>::from_string_literal(b"POSIX")).with_c_str(|__s| {
        (*name.upgrade().deref())[..(*name.upgrade().deref()).len().saturating_sub(1)] == *__s
    }));
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct std___cpp2rust_c_locale {
    #[offset(0)]
    category_: i32,
    #[offset(8)]
    #[byte_size(32)]
    old_: Vec<i8>,
    #[offset(40)]
    is_valid_: bool,
}
impl std___cpp2rust_c_locale {
    pub fn constructor_1(this: Ptr<Self>, mut category: i32, name: LvalueRef<Const<Vec<i8>>>) {
        let name = name.const_cast();
        field!(this, category_).write(category);
        field!(this, old_).write({
            let mut __bytes = (libcc2rs::c_setlocale((category), (Ptr::<i8>::null()))).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        field!(this, is_valid_).write(true);
        if (&(*this.upgrade().deref()).old_) != (&(*name.upgrade().deref())) {
            let __rhs = !((libcc2rs::c_setlocale((category), (name.decay()))).is_null());
            field!(this, is_valid_).write(__rhs);
        }
    }
    pub fn is_valid(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return this.with(|__s| __s.is_valid_);
    }
}
impl Destructible for std___cpp2rust_c_locale {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_setlocale(
            (this.with(|__s| __s.category_)),
            (field_ref!(this, old_).decay()),
        );
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, old_)));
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
        CxxVector::construct((field_ptr!(this, facets)), ((64_usize),));
        CxxVector::construct(
            (field_ptr!(this, names)),
            ((7_usize), ((name).clone()).bind_lvalue_const()),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_locale_impl>>) {
        let other = other.const_cast();
        field!(this, references).write(1_usize);
        field!(this, is_named).write(other.with(|__s| __s.is_named));
        CxxVector::construct(
            (field_ptr!(this, facets)),
            ((field_ptr!(other, facets)).bind_lvalue_const(),),
        );
        CxxVector::construct(
            (field_ptr!(this, names)),
            ((field_ptr!(other, names)).bind_lvalue_const(),),
        );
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
                if !((it.with(|__s| __s.facet.clone())).is_null()) {
                    field!(it.with(|__s| __s.facet.clone()), references_).with_mut(|__v| {
                        __v.prefix_inc();
                    });
                }
            }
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
        if (index >= ((*this.upgrade().deref()).facets).size()) {
            CxxVector::resize(
                (field_ptr!(this, facets)).bind_lvalue(),
                ((index).wrapping_add(1_usize)),
            );
        }
        if !((facet).is_null()) {
            field!(facet, references_).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
        let mut old: Ptr<std_locale_facet> =
            ({ ((*this.upgrade().deref()).facets).element((index)) }).with(|__s| __s.facet.clone());
        field!(
            ({ ((*this.upgrade().deref()).facets).element((index)) }),
            facet
        )
        .write((facet).clone());
        field!(
            ({ ((*this.upgrade().deref()).facets).element((index)) }),
            category
        )
        .write(category);
        field!(
            ({ ((*this.upgrade().deref()).facets).element((index)) }),
            is_made
        )
        .write(is_made);
        if (!((old).is_null()))
            && (field!(old, references_).with_mut(|__v| __v.prefix_dec().clone()) == 0_usize)
        {
            {
                let __p = (old).clone();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
        }
    }
    pub fn replace(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
        mut categories: i32,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let mut i: usize = 1_usize;
            'loop_: while (i < ((*this.upgrade().deref()).facets).size()) {
                'for_body: {
                    if ((({ ((*this.upgrade().deref()).facets).element((i)) })
                        .with(|__s| __s.category)
                        & categories)
                        != 0)
                    {
                        ({
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this.clone()),
                                i,
                                Ptr::<std_locale_facet>::null(),
                                (0 as i32),
                                false,
                            )
                        });
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 1_usize;
            'loop_: while ({ i } < { ((*other.upgrade().deref()).facets).size() }) {
                'for_body: {
                    if (({
                        ({ ((*other.upgrade().deref()).facets).element((i)) })
                            .with(|__s| __s.category)
                    } & { categories })
                        != 0)
                    {
                        ({
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this.clone()),
                                i,
                                ({ ((*other.upgrade().deref()).facets).element((i)) })
                                    .with(|__s| __s.facet.clone()),
                                ({ ((*other.upgrade().deref()).facets).element((i)) })
                                    .with(|__s| __s.category),
                                ({ ((*other.upgrade().deref()).facets).element((i)) })
                                    .with(|__s| __s.is_made),
                            )
                        });
                    }
                }
                i.prefix_inc();
            }
        }
        field!(this, is_named)
            .write((this.with(|__s| __s.is_named)) && (other.with(|__s| __s.is_named)));
        {
            let mut i: i32 = 0;
            'loop_: while (i < 6) {
                'for_body: {
                    if ((categories & (1 << i)) != 0) {
                        match (
                            ({ ((*this.upgrade().deref()).names).element((i as usize)) }),
                            ({ ((*other.upgrade().deref()).names).element((i as usize)) }),
                        ) {
                            (__tmp_6, __tmp_7) => {
                                __tmp_6.write(({ (*__tmp_7.upgrade().deref()).clone() }));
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
                        == (&(*({ ((*this.upgrade().deref()).names).element((0_usize)) })
                            .upgrade()
                            .deref())));
            }
        }
        if (!(this.with(|__s| __s.is_named))) || (same) {
            __return.write(if this.with(|__s| __s.is_named) {
                (*({ ((*this.upgrade().deref()).names).element((0_usize)) })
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
            'loop_: while (i < 12) {
                'for_body: {
                    if (i != 0) {
                        {
                            (*result.borrow_mut()).append_chars(&[(';' as i8)]);
                        };
                    }
                    {
                        let mut __tmp_8 = {
                            ({
                                let __idx0 = (i) as usize;
                                kinds_13.with(|rc| rc.borrow()[__idx0].clone())
                            })
                        };
                        let __s = (__tmp_8).to_c_bytes();
                        (*result.borrow_mut()).append_chars(&__s);
                    };
                    {
                        (*result.borrow_mut()).append_chars(&[('=' as i8)]);
                    };
                    {
                        let mut __tmp_9 = {
                            (*({
                                ((*this.upgrade().deref()).names).element(
                                    (if (i < 6) {
                                        ({
                                            let __idx0 = (i) as usize;
                                            order_14.with(|rc| rc.borrow()[__idx0])
                                        })
                                    } else {
                                        6
                                    } as usize),
                                )
                            })
                            .upgrade()
                            .deref())
                            .clone()
                        };
                        (*result.borrow_mut()).append_chars((__tmp_9).chars());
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
            object!(other, (Vec<i8>), |other| {
                temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_10 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        other.clone(),
                        Ptr::<i8>::from_string_literal(b"LANG"),
                        LvalueRef::bind(__tmp_10.as_pointer()),
                    )
                })
            });
            object!(any, (Vec<i8>), |any| {
                temporary!(__tmp_11: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_11 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        any.clone(),
                        Ptr::<i8>::from_string_literal(b"LC_ALL"),
                        LvalueRef::bind(__tmp_11.as_pointer()),
                    )
                })
            });
            {
                let mut i: i32 = 0;
                'loop_: while (i < 7) {
                    'for_body: {
                        {
                            temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            match (
                                ({ ((*impl_.upgrade().deref()).names).element((i as usize)) }),
                                temporary!(
                                    __tmp_14,
                                    if !((*any.borrow()).len() <= 1) {
                                        (__tmp_14.as_pointer()).write((*any.borrow()).clone());
                                    } else {
                                        if (i < 6) {
                                            ({
                                                std___cpp2rust_locale_impl::environment(
                                                    __tmp_14.as_pointer(),
                                                    ({
                                                        let __idx0 = (i) as usize;
                                                        kinds_15
                                                            .with(|rc| rc.borrow()[__idx0].clone())
                                                    }),
                                                    LvalueRef::bind(other.as_pointer()),
                                                )
                                            });
                                        } else {
                                            (__tmp_14.as_pointer())
                                                .write((*other.borrow()).clone());
                                        };
                                    }
                                ),
                            ) {
                                (__tmp_12, __tmp_13) => {
                                    __tmp_12.write(
                                        __tmp_13.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                    );
                                }
                            }
                        };
                    }
                    i.prefix_inc();
                }
            }
        } else if ((*text.borrow()).find_chars(&[('=' as i8)], (0_usize)) != usize::MAX) {
            {
                let mut i: i32 = 0;
                'loop_: while (i < 6) {
                    'for_body: {
                        let mut begin: usize = {
                            temporary!(__tmp_15: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            (*text.borrow()).find_chars(
                                (*temporary!(
                                    __tmp_15 = Rc::new(RefCell::new({
                                        let mut __tmp2 = ({
                                            let mut __bytes = ({
                                                let __idx0 = (i) as usize;
                                                kinds_15.with(|rc| rc.borrow()[__idx0].clone())
                                            })
                                            .to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        });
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
                                (0_usize),
                            )
                        };
                        if (begin != usize::MAX) {
                            begin = ((*text.borrow()).find_chars(&[('=' as i8)], (begin)))
                                .wrapping_add(1_usize);
                            let mut end: usize =
                                (*text.borrow()).find_chars(&[(';' as i8)], (begin));
                            {
                                temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                match (
                                    ({ ((*impl_.upgrade().deref()).names).element((i as usize)) }),
                                    temporary!(
                                        __tmp_18 = Rc::new(RefCell::new({
                                            let mut __tmp1 = (*text.borrow())[(begin)
                                                ..::std::cmp::min(
                                                    (begin).saturating_add(
                                                        (if (end == usize::MAX) {
                                                            usize::MAX
                                                        } else {
                                                            (end).wrapping_sub(begin)
                                                        }),
                                                    ),
                                                    (*text.borrow()).len().saturating_sub(1),
                                                )]
                                                .to_vec();
                                            __tmp1.push(0);
                                            __tmp1
                                        }))
                                    ),
                                ) {
                                    (__tmp_16, __tmp_17) => {
                                        __tmp_16.write(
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
            match (
                ({ ((*impl_.upgrade().deref()).names).element((6_usize)) }),
                ({ ((*impl_.upgrade().deref()).names).element((0_usize)) }),
            ) {
                (__tmp_19, __tmp_20) => {
                    __tmp_19.write(({ (*__tmp_20.upgrade().deref()).clone() }));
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
                if ({ __cpp2rust_is_classic_12(LvalueRef::bind((it).clone())) }) {
                    {
                        let __s = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                        it.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                    };
                } else if {
                    temporary!(__tmp_21: Value<std___cpp2rust_c_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        std___cpp2rust_c_locale::is_valid(LvalueRef::bind(temporary!(
                            __tmp_21,
                            std___cpp2rust_c_locale::constructor_1(
                                __tmp_21.as_pointer(),
                                6,
                                LvalueRef::bind((it).clone())
                            )
                        )))
                    })
                } {
                    {
                        let __p = impl_;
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
            'loop_: while (i < ((*this.upgrade().deref()).facets).size()) {
                'for_body: {
                    ({
                        std___cpp2rust_locale_impl::set(
                            LvalueRef::bind(this.clone()),
                            i,
                            Ptr::<std_locale_facet>::null(),
                            (0 as i32),
                            false,
                        )
                    });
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
        let _ = classic_16.with(|_| ());
        return LvalueRef::bind(classic_16.with(|v| v.as_pointer()));
    }
}
pub fn __cpp2rust_global_locale_11() -> LvalueRef<std_locale> {
    let _ = global_17.with(|_| ());
    return LvalueRef::bind(global_17.with(|v| v.as_pointer()));
}
impl std_locale {}
impl std_locale {}
impl std_locale {}
impl std_locale {}
impl std_locale {}
impl Destructible for std_locale {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (field!(this.with(|__s| __s.impl__.clone()), references)
            .with_mut(|__v| __v.prefix_dec().clone())
            == 0_usize)
        {
            {
                let __p = this.with(|__s| __s.impl__.clone());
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
        field!(other.with(|__s| __s.impl__.clone()), references).with_mut(|__v| {
            __v.prefix_inc();
        });
        if (field!(this.with(|__s| __s.impl__.clone()), references)
            .with_mut(|__v| __v.prefix_dec().clone())
            == 0_usize)
        {
            {
                let __p = this.with(|__s| __s.impl__.clone());
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                    __p.delete();
                }
            };
        }
        field!(this, impl__).write(other.with(|__s| __s.impl__.clone()));
        return LvalueRef::bind((this).clone());
    }
}
impl std_locale {
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std___cpp2rust_locale_impl::name(
                LvalueRef::bind(this.with(|__s| __s.impl__.clone())),
                __return.clone(),
            )
        });
        return;
    }
}
impl std_locale {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_locale>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({ this.with(|__s| __s.impl__.clone()) } == {
            other.with(|__s| __s.impl__.clone())
        }) || ((this.with(|__s| __s.impl__.clone()).with(|__s| __s.is_named))
            && (other
                .with(|__s| __s.impl__.clone())
                .with(|__s| __s.is_named))
            && (Cpp17EqualityComparable::is_equal(
                (field_ptr!(this.with(|__s| __s.impl__.clone()), names)).bind_lvalue_const(),
                (field_ptr!(other.with(|__s| __s.impl__.clone()), names)).bind_lvalue_const(),
            )));
    }
}
impl std_locale {
    pub fn global(__return: Ptr<std_locale>, loc: LvalueRef<Const<std_locale>>) {
        let loc = loc.const_cast();
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_11() }).as_pointer();
        object!(
            old,
            std_locale::constructor_2(LvalueRef::bind((global).clone()))
        );
        std_locale::copy_assign(
            LvalueRef::bind((global).clone()),
            LvalueRef::bind((loc).clone()),
        );
        if {
            temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(
                __tmp_23,
                ({ std_locale::name(LvalueRef::bind((loc).clone()), __tmp_23.as_pointer(),) })
            ),)
            {
                (__tmp_22,) => (Ptr::<i8>::from_string_literal(b"*")).with_c_str(|__s| {
                    (*__tmp_22.upgrade().deref())
                        [..(*__tmp_22.upgrade().deref()).len().saturating_sub(1)]
                        != *__s
                }),
            }
        } {
            {
                temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                libcc2rs::c_setlocale(
                    (6),
                    (temporary!(
                        __tmp_24,
                        ({
                            std_locale::name(LvalueRef::bind((loc).clone()), __tmp_24.as_pointer())
                        })
                    )
                    .decay()),
                )
            };
        }
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(old.as_pointer()));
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
        let mut index: usize = ({ std_locale_id::__index(LvalueRef::bind((which).clone())) });
        return if ({ index } < {
            ((*this.with(|__s| __s.impl__.clone()).upgrade().deref()).facets).size()
        }) {
            ({ ((*this.with(|__s| __s.impl__.clone()).upgrade().deref()).facets).element((index)) })
                .with(|__s| __s.facet.clone())
        } else {
            Ptr::<std_locale_facet>::null()
        };
    }
}
impl std_locale {
    pub fn __install(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut added: Ptr<std_locale_facet>,
        mut is_made: bool,
    ) {
        let this = this.const_cast();
        let which = which.const_cast();
        ({
            std___cpp2rust_locale_impl::set(
                LvalueRef::bind(this.with(|__s| __s.impl__.clone())),
                ({ std_locale_id::__index(LvalueRef::bind((which).clone())) }),
                (added).clone(),
                ({ std_locale_id::__get_category(LvalueRef::bind((which).clone())) }),
                is_made,
            )
        });
    }
}
impl std_locale {
    pub fn __name_of(this: LvalueRef<Const<Self>>, mut category: i32) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        let mut index: i32 = 0;
        'loop_: while ((category >> index) != 1) {
            index.prefix_inc();
        }
        return LvalueRef::bind(
            ({
                ((*this.with(|__s| __s.impl__.clone()).upgrade().deref()).names)
                    .element((index as usize))
            }),
        );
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
        return ({
            let __p = Ptr::alloc(<std_ctype_byname_char_ as ZeroInitialization>::zero_init());
            std_ctype_byname_char_::constructor_2(
                __p.clone(),
                LvalueRef::bind(
                    ({ std_locale::__name_of(LvalueRef::bind((loc).clone()), (1 as i32)) })
                        .const_cast(),
                ),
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
        return ({
            let __p = Ptr::alloc(<std_numpunct_byname_char_ as ZeroInitialization>::zero_init());
            std_numpunct_byname_char_::constructor_2(
                __p.clone(),
                LvalueRef::bind(
                    ({ std_locale::__name_of(LvalueRef::bind((loc).clone()), (2 as i32)) })
                        .const_cast(),
                ),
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
pub fn __cpp2rust_find_facet_18(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = ({
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_19.with(|v| v.as_pointer())),
        )
    });
    if (found).is_null() {
        let mut made: Ptr<std_ctype_char_> = ({
            std___cpp2rust_standard_facet_std_ctype_char__::make(LvalueRef::bind((loc).clone()))
        });
        if !((made).is_null()) {
            ({
                std_locale::__install(
                    LvalueRef::bind((loc).clone()),
                    LvalueRef::bind(id_19.with(|v| v.as_pointer())),
                    (made).map_non_null(|__p| field_ptr!(__p, __base)),
                    true,
                )
            });
        }
        return made;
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
pub fn __cpp2rust_find_facet_20(
    loc: LvalueRef<Const<std_locale>>,
) -> Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = ({
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_21.with(|v| v.as_pointer())),
        )
    });
    if (found).is_null() {
        let mut made: Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> =
            ({
                std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( (loc ).clone() ) , )
            });
        if !((made).is_null()) {
            ({
                std_locale::__install(
                    LvalueRef::bind((loc).clone()),
                    LvalueRef::bind(id_21.with(|v| v.as_pointer())),
                    (made).map_non_null(|__p| field_ptr!(__p, __base)),
                    true,
                )
            });
        }
        return made;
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
pub fn __cpp2rust_find_facet_22(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_numpunct_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = ({
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_23.with(|v| v.as_pointer())),
        )
    });
    if (found).is_null() {
        let mut made: Ptr<std_numpunct_char_> = ({
            std___cpp2rust_standard_facet_std_numpunct_char__::make(LvalueRef::bind((loc).clone()))
        });
        if !((made).is_null()) {
            ({
                std_locale::__install(
                    LvalueRef::bind((loc).clone()),
                    LvalueRef::bind(id_23.with(|v| v.as_pointer())),
                    (made).map_non_null(|__p| field_ptr!(__p, __base)),
                    true,
                )
            });
        }
        return made;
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
pub fn __cpp2rust_find_facet_24(
    loc: LvalueRef<Const<std_locale>>,
) -> Ptr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = ({
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_25.with(|v| v.as_pointer())),
        )
    });
    if (found).is_null() {
        let mut made: Ptr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___> =
            ({
                std___cpp2rust_standard_facet_std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( (loc ).clone() ) , )
            });
        if !((made).is_null()) {
            ({
                std_locale::__install(
                    LvalueRef::bind((loc).clone()),
                    LvalueRef::bind(id_25.with(|v| v.as_pointer())),
                    (made).map_non_null(|__p| field_ptr!(__p, __base)),
                    true,
                )
            });
        }
        return made;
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
pub fn use_facet_26(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_ctype_char_> =
        ({ __cpp2rust_find_facet_18(LvalueRef::bind((loc).clone())) });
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
pub fn use_facet_27(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> =
        ({ __cpp2rust_find_facet_20(LvalueRef::bind((loc).clone())) });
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
pub fn use_facet_28(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_numpunct_char_> =
        ({ __cpp2rust_find_facet_22(LvalueRef::bind((loc).clone())) });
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
pub fn use_facet_29(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___> =
        ({ __cpp2rust_find_facet_24(LvalueRef::bind((loc).clone())) });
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
libcc2rs::shared_static!(
    static last_10: Value<usize> = Rc::new(RefCell::new(0_usize));
);
libcc2rs::shared_static!(
    static kinds_13: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
libcc2rs::shared_static!(
    static order_14: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 3, 2, 4, 5])));
);
libcc2rs::shared_static!(
    static kinds_15: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"LC_CTYPE"),
        Ptr::<i8>::from_string_literal(b"LC_NUMERIC"),
        Ptr::<i8>::from_string_literal(b"LC_COLLATE"),
        Ptr::<i8>::from_string_literal(b"LC_TIME"),
        Ptr::<i8>::from_string_literal(b"LC_MONETARY"),
        Ptr::<i8>::from_string_literal(b"LC_MESSAGES"),
    ])));
);
libcc2rs::shared_static!(
    static classic_16: Value<std_locale> = {
        let __static: Value<std_locale> = {
            let __v: Value<std_locale> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_locale::constructor_3(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"C"));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                classic_16.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static global_17: Value<std_locale> = {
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
                global_17.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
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
                LvalueRef::bind(({ generic_category_30() }).const_cast()),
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
                category_: (({ generic_category_30() }).const_cast()),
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
                LvalueRef::bind(({ system_category_31() }).const_cast()),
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
                category_: (({ system_category_31() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_32(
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
            temporary!(__tmp_25: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_25 = Rc::new(RefCell::new(
                        ({
                            std_error_category::default_error_condition_virtual(
                                LvalueRef::bind(this.clone()),
                                code,
                            )
                        })
                    ))
                );
                operator_eq_32(
                    LvalueRef::bind(__tmp_25.as_pointer()),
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
                LvalueRef::bind(({ generic_category_30() }).const_cast()),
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
pub fn generic_category_30() -> LvalueRef<Const<std_error_category>> {
    let _ = category_33.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_33.with(|v| v.as_pointer()), __base));
}
pub fn system_category_31() -> LvalueRef<Const<std_error_category>> {
    let _ = category_34.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_34.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_26,
                    ({
                        std_error_code::message(
                            LvalueRef::bind(code.as_pointer()),
                            __tmp_26.as_pointer(),
                        )
                    })
                )),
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
            temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_27 = Rc::new(RefCell::new({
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
                                __tmp_28,
                                ({
                                    std_error_code::message(
                                        LvalueRef::bind(code.as_pointer()),
                                        __tmp_28.as_pointer(),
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
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write((*code.borrow()).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, mut code: std_error_code, mut what: Ptr<i8>) {
        {
            temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_29 = Rc::new(RefCell::new({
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
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_30 = Rc::new(RefCell::new({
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
        std_runtime_error::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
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
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_system_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
libcc2rs::shared_static!(
    static category_33: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_33.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_34: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_34.with(Value::clone).as_pointer(),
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
pub fn operator_bitand_35(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (((a as i32) & (b as i32)) as std__Ios_Fmtflags);
}
pub fn operator_bitor_36(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (((a as i32) | (b as i32)) as std__Ios_Fmtflags);
}
pub fn operator_bitnot_37(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return ((!(a as i32)) as std__Ios_Fmtflags);
}
pub fn operator_bitor_assign_38(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ ({ operator_bitor_36((a.read()), b) }) }, (a).clone()) {
            (__tmp_32, __tmp_31) => {
                __tmp_31.write(__tmp_32);
                __tmp_31
            }
        },
    );
}
pub fn operator_bitand_assign_39(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ ({ operator_bitand_35((a.read()), b) }) }, (a).clone()) {
            (__tmp_34, __tmp_33) => {
                __tmp_33.write(__tmp_34);
                __tmp_33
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
pub fn operator_bitand_40(mut a: std__Ios_Openmode, mut b: std__Ios_Openmode) -> std__Ios_Openmode {
    return (((a as i32) & (b as i32)) as std__Ios_Openmode);
}
pub fn operator_bitor_41(mut a: std__Ios_Openmode, mut b: std__Ios_Openmode) -> std__Ios_Openmode {
    return (((a as i32) | (b as i32)) as std__Ios_Openmode);
}
pub type std__Ios_Iostate = i32;
pub const std__Ios_Iostate__S_goodbit: std__Ios_Iostate = 0;
pub const std__Ios_Iostate__S_badbit: std__Ios_Iostate = 1;
pub const std__Ios_Iostate__S_eofbit: std__Ios_Iostate = 2;
pub const std__Ios_Iostate__S_failbit: std__Ios_Iostate = 4;
pub fn operator_bitand_42(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return (((a as i32) & (b as i32)) as std__Ios_Iostate);
}
pub fn operator_bitor_43(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return (((a as i32) | (b as i32)) as std__Ios_Iostate);
}
pub fn operator_bitor_assign_44(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ ({ operator_bitor_43((a.read()), b) }) }, (a).clone()) {
            (__tmp_36, __tmp_35) => {
                __tmp_35.write(__tmp_36);
                __tmp_35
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
            if __type == ::std::any::TypeId::of::<std_error_category>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_error_category> for std___cpp2rust_iostream_category {
    fn upcast(__p: Ptr<std___cpp2rust_iostream_category>) -> Ptr<std_error_category> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_iostream_category> for std_error_category {
    fn downcast(__p: Ptr<std_error_category>) -> Ptr<std___cpp2rust_iostream_category> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_iostream_category>(offset_of_field!(
                std___cpp2rust_iostream_category,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_iostream_category {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_iostream_category>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            let mut __bytes = (if (code == (std_io_errc_stream as i32)) {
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
pub fn iostream_category_45() -> LvalueRef<Const<std_error_category>> {
    let _ = category_46.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_46.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_47(mut code: std_io_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            (code as i32),
            LvalueRef::bind(({ iostream_category_45() }).const_cast()),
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
libcc2rs::shared_static!(
    pub static boolalpha_48: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_boolalpha));
);
libcc2rs::shared_static!(
    pub static dec_49: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_dec));
);
libcc2rs::shared_static!(
    pub static fixed_50: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_fixed));
);
libcc2rs::shared_static!(
    pub static hex_51: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_hex));
);
libcc2rs::shared_static!(
    pub static internal_52: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_internal));
);
libcc2rs::shared_static!(
    pub static left_53: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_left));
);
libcc2rs::shared_static!(
    pub static oct_54: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_oct));
);
libcc2rs::shared_static!(
    pub static right_55: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_right));
);
libcc2rs::shared_static!(
    pub static scientific_56: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_scientific));
);
libcc2rs::shared_static!(
    pub static showbase_57: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showbase));
);
libcc2rs::shared_static!(
    pub static showpoint_58: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpoint));
);
libcc2rs::shared_static!(
    pub static showpos_59: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpos));
);
libcc2rs::shared_static!(
    pub static skipws_60: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_skipws));
);
libcc2rs::shared_static!(
    pub static unitbuf_61: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_unitbuf));
);
libcc2rs::shared_static!(
    pub static uppercase_62: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_uppercase));
);
libcc2rs::shared_static!(
    pub static adjustfield_63: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(
        ({
            operator_bitor_36(
                ({ operator_bitor_36(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right) }),
                std__Ios_Fmtflags__S_internal,
            )
        }),
    ));
);
libcc2rs::shared_static!(
    pub static basefield_64: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(
        ({
            operator_bitor_36(
                ({ operator_bitor_36(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct) }),
                std__Ios_Fmtflags__S_hex,
            )
        }),
    ));
);
libcc2rs::shared_static!(
    pub static floatfield_65: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(
        ({ operator_bitor_36(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed) }),
    ));
);
libcc2rs::shared_static!(
    pub static badbit_66: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_badbit));
);
libcc2rs::shared_static!(
    pub static eofbit_67: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_eofbit));
);
libcc2rs::shared_static!(
    pub static failbit_68: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_failbit));
);
libcc2rs::shared_static!(
    pub static goodbit_69: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_goodbit));
);
libcc2rs::shared_static!(
    pub static app_70: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_app));
);
libcc2rs::shared_static!(
    pub static ate_71: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_ate));
);
libcc2rs::shared_static!(
    pub static binary_72: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_bin));
);
libcc2rs::shared_static!(
    pub static in_73: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_in));
);
libcc2rs::shared_static!(
    pub static out_74: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_out));
);
libcc2rs::shared_static!(
    pub static trunc_75: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_trunc));
);
libcc2rs::shared_static!(
    pub static beg_76: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_beg));
);
libcc2rs::shared_static!(
    pub static cur_77: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_cur));
);
libcc2rs::shared_static!(
    pub static end_78: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_end));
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        })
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
impl Upcast<std_system_error> for std_ios_base_failure {
    fn upcast(__p: Ptr<std_ios_base_failure>) -> Ptr<std_system_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ios_base_failure> for std_system_error {
    fn downcast(__p: Ptr<std_system_error>) -> Ptr<std_ios_base_failure> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ios_base_failure>(offset_of_field!(std_ios_base_failure, __base))
        })
    }
}
impl Upcast<std_runtime_error> for std_ios_base_failure {
    fn upcast(__p: Ptr<std_ios_base_failure>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_ios_base_failure> for std_runtime_error {
    fn downcast(__p: Ptr<std_runtime_error>) -> Ptr<std_ios_base_failure> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(std_ios_base_failure, __base))
        })
    }
}
impl Upcast<std_exception> for std_ios_base_failure {
    fn upcast(__p: Ptr<std_ios_base_failure>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base))
    }
}
impl Downcast<std_ios_base_failure> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_ios_base_failure> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_ios_base_failure>(offset_of_field!(std_ios_base_failure, __base))
        })
    }
}
impl Polymorphic for std_ios_base_failure {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_ios_base_failure>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
struct std_ios_base___callback {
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
            if __type == ::std::any::TypeId::of::<std_ios_base>() {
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
    };
}
impl Polymorphic for std_ios_base {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_ios_base>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        return this.with(|__s| __s.flags_);
    }
    pub fn flags_5(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = this.with(|__s| __s.flags_);
        field!(this, flags_).write(flags);
        return old;
    }
    pub fn setf_6(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = this.with(|__s| __s.flags_);
        operator_bitor_assign_38(LvalueRef::bind(field_ptr!(this, flags_)), flags);
        return old;
    }
    pub fn setf_7(
        this: LvalueRef<Self>,
        mut flags: std__Ios_Fmtflags,
        mut mask: std__Ios_Fmtflags,
    ) -> std__Ios_Fmtflags {
        let this = this.as_pointer();
        let mut old: std__Ios_Fmtflags = this.with(|__s| __s.flags_);
        let __rhs = ({
            operator_bitor_36(
                ({
                    operator_bitand_35(this.with(|__s| __s.flags_), ({ operator_bitnot_37(mask) }))
                }),
                ({ operator_bitand_35(flags, mask) }),
            )
        });
        field!(this, flags_).write(__rhs);
        return old;
    }
    pub fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_pointer();
        operator_bitand_assign_39(
            LvalueRef::bind(field_ptr!(this, flags_)),
            ({ operator_bitnot_37(mask) }),
        );
    }
    pub fn precision_9(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.const_cast();
        return this.with(|__s| __s.precision_);
    }
    pub fn precision_10(this: LvalueRef<Self>, mut precision: isize) -> isize {
        let this = this.as_pointer();
        let mut old: isize = this.with(|__s| __s.precision_);
        field!(this, precision_).write(precision);
        return old;
    }
    pub fn width_11(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.const_cast();
        return this.with(|__s| __s.width_);
    }
    pub fn width_12(this: LvalueRef<Self>, mut width: isize) -> isize {
        let this = this.as_pointer();
        let mut old: isize = this.with(|__s| __s.width_);
        field!(this, width_).write(width);
        return old;
    }
    pub fn sync_with_stdio(mut sync: bool) -> bool {
        let mut old: bool = synced_79.with(|rc| *rc.borrow());
        synced_79.with(|rc| *rc.borrow_mut() = sync);
        return old;
    }
    pub fn imbue(
        this: LvalueRef<Self>,
        __return: Ptr<std_locale>,
        loc: LvalueRef<Const<std_locale>>,
    ) {
        let this = this.as_pointer();
        let loc = loc.const_cast();
        object!(
            old,
            std_locale::constructor_2(LvalueRef::bind(field_ptr!(this, locale_)))
        );
        std_locale::copy_assign(
            LvalueRef::bind(field_ptr!(this, locale_)),
            LvalueRef::bind((loc).clone()),
        );
        ({
            std_ios_base::__notify(
                LvalueRef::bind(this.clone()),
                std_ios_base_event_imbue_event,
            )
        });
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(old.as_pointer()));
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
        return (*next_80.with(Value::clone).borrow_mut()).postfix_inc();
    }
    pub fn iword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<i64> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index,) }).as_pointer(),
            number
        ));
    }
    pub fn pword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<AnyPtr> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            ({ std_ios_base::__word(LvalueRef::bind(this.clone()), index,) }).as_pointer(),
            pointer
        ));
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
            next: this.with(|__s| __s.callbacks_.clone()),
        }));
    }
    fn constructor_2(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        field!(this, flags_)
            .write(({ operator_bitor_36((4096 as std__Ios_Fmtflags), (2 as std__Ios_Fmtflags)) }));
        field!(this, precision_).write(6_isize);
        field!(this, width_).write(0_isize);
        field!(this, state_).write((0 as std__Ios_Iostate));
        field!(this, exceptions_).write((0 as std__Ios_Iostate));
        field!(this, callbacks_).write(Ptr::<std_ios_base___callback>::null());
        field!(this, words_).write(Ptr::<std___cpp2rust_stream_word>::null());
        std_locale::constructor_1(field_ptr!(this, locale_));
    }
    fn __notify(this: LvalueRef<Self>, mut event: std_ios_base_event) {
        let this = this.as_pointer();
        {
            let mut it: Ptr<std_ios_base___callback> = this.with(|__s| __s.callbacks_.clone());
            'loop_: while !((it).is_null()) {
                'for_body: {
                    ({
                        it.with(|__s| __s.function.clone()).call(
                            event,
                            LvalueRef::bind((this).clone()),
                            it.with(|__s| __s.index),
                        )
                    });
                }
                it = it.with(|__s| __s.next.clone());
            }
        }
    }
    fn __forget(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while !((this.with(|__s| __s.callbacks_.clone())).is_null()) {
            let mut next: Ptr<std_ios_base___callback> = this
                .with(|__s| __s.callbacks_.clone())
                .with(|__s| __s.next.clone());
            this.with(|__s| __s.callbacks_.clone()).delete();
            field!(this, callbacks_).write((next).clone());
        }
        'loop_: while !((this.with(|__s| __s.words_.clone())).is_null()) {
            let mut next: Ptr<std___cpp2rust_stream_word> = this
                .with(|__s| __s.words_.clone())
                .with(|__s| __s.next.clone());
            this.with(|__s| __s.words_.clone()).delete();
            field!(this, words_).write((next).clone());
        }
    }
    fn __word(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<std___cpp2rust_stream_word> {
        let this = this.as_pointer();
        {
            let mut it: Ptr<std___cpp2rust_stream_word> = this.with(|__s| __s.words_.clone());
            'loop_: while !((it).is_null()) {
                'for_body: {
                    if ({ it.with(|__s| __s.index) } == { index }) {
                        return LvalueRef::bind(it);
                    }
                }
                it = it.with(|__s| __s.next.clone());
            }
        }
        field!(this, words_).write(Ptr::alloc(std___cpp2rust_stream_word {
            index: index,
            number: 0_i64,
            pointer: AnyPtr::default(),
            next: this.with(|__s| __s.words_.clone()),
        }));
        return LvalueRef::bind(this.with(|__s| __s.words_.clone()));
    }
    fn __copy_format(this: LvalueRef<Self>, other: LvalueRef<Const<std_ios_base>>) {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({ std_ios_base::__forget(LvalueRef::bind(this.clone())) });
        let mut last: Ptr<Ptr<std_ios_base___callback>> = (field_ptr!(this, callbacks_));
        {
            let mut it: Ptr<std_ios_base___callback> = other.with(|__s| __s.callbacks_.clone());
            'loop_: while !((it).is_null()) {
                'for_body: {
                    last.write(Ptr::alloc(std_ios_base___callback {
                        function: it.with(|__s| __s.function.clone()),
                        index: it.with(|__s| __s.index),
                        next: Ptr::<std_ios_base___callback>::null(),
                    }));
                    last = (field_ptr!((last.read()), next));
                }
                it = it.with(|__s| __s.next.clone());
            }
        }
        {
            let mut it: Ptr<std___cpp2rust_stream_word> = other.with(|__s| __s.words_.clone());
            'loop_: while !((it).is_null()) {
                'for_body: {
                    let word: Ptr<std___cpp2rust_stream_word> = ({
                        std_ios_base::__word(
                            LvalueRef::bind(this.clone()),
                            it.with(|__s| __s.index),
                        )
                    })
                    .as_pointer();
                    field!(word, number).write(it.with(|__s| __s.number));
                    field!(word, pointer).write(it.with(|__s| __s.pointer.clone()));
                }
                it = it.with(|__s| __s.next.clone());
            }
        }
        field!(this, flags_).write(other.with(|__s| __s.flags_));
        field!(this, precision_).write(other.with(|__s| __s.precision_));
        field!(this, width_).write(other.with(|__s| __s.width_));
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
        ({
            std_ios_base::__notify(
                LvalueRef::bind(this.clone()),
                std_ios_base_event_erase_event,
            )
        });
        ({ std_ios_base::__forget(LvalueRef::bind(this.clone())) });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, locale_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
libcc2rs::shared_static!(
    static category_46: Value<std___cpp2rust_iostream_category> = {
        let __static: Value<std___cpp2rust_iostream_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_iostream_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_iostream_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_46.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static synced_79: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    static next_80: Value<i32> = Rc::new(RefCell::new(0));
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
                if __type
                    == ::std::any::TypeId::of::<std_basic_streambuf_char__std_char_traits_char__>()
                {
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
impl Polymorphic for std_basic_streambuf_char__std_char_traits_char__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
                this.clone(),
            ))
        });
    }
    pub fn snextc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if {
            temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_38: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_37 = Rc::new(RefCell::new(
                        ({
                            std_basic_streambuf_char__std_char_traits_char__::sbumpc(
                                LvalueRef::bind(this.clone()),
                            )
                        })
                    ))
                );
                temporary!(__tmp_38 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                char_traits_eq_int_type_82(
                    LvalueRef::bind(__tmp_37.as_pointer()),
                    LvalueRef::bind(__tmp_38.as_pointer()),
                )
            })
        } {
            ({ char_traits_eof_81() })
        } else {
            ({
                std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                    this.clone(),
                ))
            })
        };
    }
    pub fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if ({ this.with(|__s| __s.gptr_.clone()) } != { this.with(|__s| __s.egptr_.clone()) }) {
            let mut c: i32 = ({
                char_traits_to_int_type_83(LvalueRef::bind(this.with(|__s| __s.gptr_.clone())))
            });
            field!(this, gptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return c;
        }
        return ({
            std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
                this.clone(),
            ))
        });
    }
    pub fn sgetc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if ({ this.with(|__s| __s.gptr_.clone()) } != {
            this.with(|__s| __s.egptr_.clone())
        }) {
            ({ char_traits_to_int_type_83(LvalueRef::bind(this.with(|__s| __s.gptr_.clone()))) })
        } else {
            ({
                std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                    LvalueRef::bind(this.clone()),
                )
            })
        };
    }
    pub fn sputc(this: LvalueRef<Self>, c: i8) -> i32 {
        let this = this.as_pointer();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        if ({ this.with(|__s| __s.pptr_.clone()) } != { this.with(|__s| __s.epptr_.clone()) }) {
            this.with(|__s| __s.pptr_.clone()).write({ (*c.borrow()) });
            field!(this, pptr_).with_mut(|__v| {
                __v.prefix_inc();
            });
            return ({ char_traits_to_int_type_83(LvalueRef::bind(c.as_pointer())) });
        }
        return ({
            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                LvalueRef::bind(this.clone()),
                ({ char_traits_to_int_type_83(LvalueRef::bind(c.as_pointer())) }),
            )
        });
    }
    pub fn sputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return ({
            std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
                LvalueRef::bind(this.clone()),
                chars,
                n,
            )
        });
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
        field!(this, eback_).write(other.with(|__s| __s.eback_.clone()));
        field!(this, gptr_).write(other.with(|__s| __s.gptr_.clone()));
        field!(this, egptr_).write(other.with(|__s| __s.egptr_.clone()));
        field!(this, pbase_).write(other.with(|__s| __s.pbase_.clone()));
        field!(this, pptr_).write(other.with(|__s| __s.pptr_.clone()));
        field!(this, epptr_).write(other.with(|__s| __s.epptr_.clone()));
        std_locale::constructor_2(
            field_ptr!(this, locale_),
            LvalueRef::bind(field_ptr!(other, locale_)),
        );
    }
    fn eback(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.eback_.clone());
    }
    fn gptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.gptr_.clone());
    }
    fn egptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.egptr_.clone());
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
        return this.with(|__s| __s.pbase_.clone());
    }
    fn pptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.pptr_.clone());
    }
    fn epptr(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.epptr_.clone());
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
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), (-1_i32 as i64));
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
            std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), (-1_i32 as i64));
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
        'loop_: while (read < n) {
            let mut available: isize = ((this.with(|__s| __s.egptr_.clone())
                - this.with(|__s| __s.gptr_.clone())) as i64
                as isize);
            if (available > 0_isize) {
                let mut count: isize = if (available < (n - read)) {
                    available
                } else {
                    (n - read)
                };
                ({
                    char_traits_copy_84(
                        chars.offset((read) as isize),
                        this.with(|__s| __s.gptr_.clone()),
                        (count as usize),
                    )
                });
                {
                    let _ptr = field!(this, gptr_);
                    _ptr.write(_ptr.read() + count)
                };
                read += count;
                continue 'loop_;
            }
            let c: Value<i32> = Rc::new(RefCell::new(
                ({
                    std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(
                        LvalueRef::bind(this.clone()),
                    )
                }),
            ));
            if {
                temporary!(__tmp_39: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(__tmp_39 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                    char_traits_eq_int_type_82(
                        LvalueRef::bind(c.as_pointer()),
                        LvalueRef::bind(__tmp_39.as_pointer()),
                    )
                })
            } {
                break;
            }
            let __rhs = ({ char_traits_to_char_type_85(LvalueRef::bind(c.as_pointer())) });
            elem!(chars, read).write(__rhs);
            read.prefix_inc();
        }
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_81() });
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if {
            temporary!(__tmp_40: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_41: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_40 = Rc::new(RefCell::new(
                        ({
                            std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                                LvalueRef::bind(this.clone()),
                            )
                        })
                    ))
                );
                temporary!(__tmp_41 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                char_traits_eq_int_type_82(
                    LvalueRef::bind(__tmp_40.as_pointer()),
                    LvalueRef::bind(__tmp_41.as_pointer()),
                )
            })
        } {
            return ({ char_traits_eof_81() });
        }
        let mut c: i32 =
            ({ char_traits_to_int_type_83(LvalueRef::bind(this.with(|__s| __s.gptr_.clone()))) });
        field!(this, gptr_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return c;
    }
    fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_81() });
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut written: isize = 0_isize;
        'loop_: while (written < n) {
            let mut available: isize = ((this.with(|__s| __s.epptr_.clone())
                - this.with(|__s| __s.pptr_.clone())) as i64
                as isize);
            if (available > 0_isize) {
                let mut count: isize = if (available < (n - written)) {
                    available
                } else {
                    (n - written)
                };
                ({
                    char_traits_copy_84(
                        this.with(|__s| __s.pptr_.clone()),
                        chars.offset((written) as isize),
                        (count as usize),
                    )
                });
                {
                    let _ptr = field!(this, pptr_);
                    _ptr.write(_ptr.read() + count)
                };
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_43: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_42 = Rc::new(RefCell::new(
                            ({
                                std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                    LvalueRef::bind(this.clone()),
                                    ({
                                        char_traits_to_int_type_83(LvalueRef::bind(
                                            chars.offset((written) as isize),
                                        ))
                                    }),
                                )
                            })
                        ))
                    );
                    temporary!(__tmp_43 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                    char_traits_eq_int_type_82(
                        LvalueRef::bind(__tmp_42.as_pointer()),
                        LvalueRef::bind(__tmp_43.as_pointer()),
                    )
                })
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    fn overflow(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_81() });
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
        field!(this, eback_).write(other.with(|__s| __s.eback_.clone()));
        field!(this, gptr_).write(other.with(|__s| __s.gptr_.clone()));
        field!(this, egptr_).write(other.with(|__s| __s.egptr_.clone()));
        field!(this, pbase_).write(other.with(|__s| __s.pbase_.clone()));
        field!(this, pptr_).write(other.with(|__s| __s.pptr_.clone()));
        field!(this, epptr_).write(other.with(|__s| __s.epptr_.clone()));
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
        field!(this, buffer_).write(
            ({
                std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    stream.with(|__s| __s.__vbase_ptr.clone()),
                ))
            }),
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return (({
            std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                this.with(|__s| __s.buffer_.clone()),
            ))
        }) as i8);
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        ({
            std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                this.with(|__s| __s.buffer_.clone()),
            ))
        });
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
                (({
                    std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                        this.with(|__s| __s.buffer_.clone()),
                    ))
                }) as i8),
                this.with(|__s| __s.buffer_.clone()),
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
        return ({
            (({
                std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32)
        } == {
            (({
                std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                    (other).clone(),
                ))
            }) as i32)
        });
    }
    pub fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((this.with(|__s| __s.buffer_.clone())).is_null())
            || (({
                std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                    this.with(|__s| __s.buffer_.clone()),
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
pub fn operator_eq_86(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_istreambuf_iterator_char__std_char_traits_char__::equal(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
pub fn operator_ne_87(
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
        field!(this, buffer_).write(
            ({
                std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    stream.with(|__s| __s.__vbase_ptr.clone()),
                ))
            }),
        );
        field!(this, failed_).write((this.with(|__s| __s.buffer_.clone())).is_null());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        mut value: i8,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if (!(this.with(|__s| __s.failed_)))
            && (({
                std_basic_streambuf_char__std_char_traits_char__::sputc(
                    LvalueRef::bind(this.with(|__s| __s.buffer_.clone())),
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
        return this.with(|__s| __s.failed_);
    }
}
impl IteratorTraits for std_ostreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
libcc2rs::shared_static!(
    pub static upper_88: Value<u16> = Rc::new(RefCell::new(((1 << 8) as u16)));
);
libcc2rs::shared_static!(
    pub static lower_89: Value<u16> = Rc::new(RefCell::new(((1 << 9) as u16)));
);
libcc2rs::shared_static!(
    pub static alpha_90: Value<u16> = Rc::new(RefCell::new(((1 << 10) as u16)));
);
libcc2rs::shared_static!(
    pub static digit_91: Value<u16> = Rc::new(RefCell::new(((1 << 11) as u16)));
);
libcc2rs::shared_static!(
    pub static xdigit_92: Value<u16> = Rc::new(RefCell::new(((1 << 12) as u16)));
);
libcc2rs::shared_static!(
    pub static space_93: Value<u16> = Rc::new(RefCell::new(((1 << 13) as u16)));
);
libcc2rs::shared_static!(
    pub static print_94: Value<u16> = Rc::new(RefCell::new(((1 << 14) as u16)));
);
libcc2rs::shared_static!(
    pub static graph_95: Value<u16> =
        Rc::new(RefCell::new(((((1 << 10) | (1 << 11)) | (1 << 2)) as u16)));
);
libcc2rs::shared_static!(
    pub static cntrl_96: Value<u16> = Rc::new(RefCell::new(((1 << 1) as u16)));
);
libcc2rs::shared_static!(
    pub static punct_97: Value<u16> = Rc::new(RefCell::new(((1 << 2) as u16)));
);
libcc2rs::shared_static!(
    pub static alnum_98: Value<u16> = Rc::new(RefCell::new((((1 << 10) | (1 << 11)) as u16)));
);
libcc2rs::shared_static!(
    pub static blank_99: Value<u16> = Rc::new(RefCell::new(1_u16));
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
            return ((((((512 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if (c <= (('f' as i8) as i32)) {
                    ((4096 as u16) as i32)
                } else {
                    0
                })) as u16);
        }
        if (c >= (('A' as i8) as i32)) && (c <= (('Z' as i8) as i32)) {
            return ((((((256 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if (c <= (('F' as i8) as i32)) {
                    ((4096 as u16) as i32)
                } else {
                    0
                })) as u16);
        }
        if (c >= (('0' as i8) as i32)) && (c <= (('9' as i8) as i32)) {
            return (((((2048 as u16) as i32) | ((4096 as u16) as i32)) | ((16384 as u16) as i32))
                as u16);
        }
        if (c == ((' ' as i8) as i32)) {
            return (((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((16384 as u16) as i32))
                as u16);
        }
        if (c == (('\t' as i8) as i32)) {
            return (((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((2 as u16) as i32)) as u16);
        }
        if (c >= (('\n' as i8) as i32)) && (c <= (('\r' as i8) as i32)) {
            return ((((8192 as u16) as i32) | ((2 as u16) as i32)) as u16);
        }
        if ((c >= 0) && (c < ((' ' as i8) as i32))) || (c == 127) {
            return (2 as u16);
        }
        return if (c > ((' ' as i8) as i32)) && (c < 127) {
            ((((4 as u16) as i32) | ((16384 as u16) as i32)) as u16)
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
            'loop_: while (c < 256) {
                'for_body: {
                    let __rhs = ({ std_ctype_base::__classic_mask(c) });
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
            'loop_: while (c < 256) {
                'for_body: {
                    let mut mask: i32 = 0;
                    mask |= if (libcc2rs::ctype::isupper((c)) != 0) {
                        ((256 as u16) as i32)
                    } else {
                        0
                    };
                    mask |= if (libcc2rs::ctype::islower((c)) != 0) {
                        ((512 as u16) as i32)
                    } else {
                        0
                    };
                    mask |= if (libcc2rs::ctype::isalpha((c)) != 0) {
                        ((1024 as u16) as i32)
                    } else {
                        0
                    };
                    mask |= if (libcc2rs::ctype::isdigit((c)) != 0) {
                        ((2048 as u16) as i32)
                    } else {
                        0
                    };
                    mask |= if (libcc2rs::ctype::isxdigit((c)) != 0) {
                        ((4096 as u16) as i32)
                    } else {
                        0
                    };
                    mask |= if (libcc2rs::ctype::isspace((c)) != 0) {
                        ((8192 as u16) as i32)
                    } else {
                        0
                    };
                    mask |= if (libcc2rs::ctype::isprint((c)) != 0) {
                        ((16384 as u16) as i32)
                    } else {
                        0
                    };
                    mask |= if (libcc2rs::ctype::iscntrl((c)) != 0) {
                        ((2 as u16) as i32)
                    } else {
                        0
                    };
                    mask |= if (libcc2rs::ctype::ispunct((c)) != 0) {
                        ((4 as u16) as i32)
                    } else {
                        0
                    };
                    mask |= if (libcc2rs::ctype::isblank((c)) != 0) {
                        ((1 as u16) as i32)
                    } else {
                        0
                    };
                    array_elem!(this, masks, c).write((mask as u16));
                }
                c.prefix_inc();
            }
        }
    }
}
libcc2rs::shared_static!(
    pub static table_size_100: Value<usize> = Rc::new(RefCell::new(256_usize));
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
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
                ));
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
impl Upcast<std_locale_facet> for std_ctype_char_ {
    fn upcast(__p: Ptr<std_ctype_char_>) -> Ptr<std_locale_facet> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ctype_char_> for std_locale_facet {
    fn downcast(__p: Ptr<std_locale_facet>) -> Ptr<std_ctype_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
        })
    }
}
impl Upcast<std_ctype_base> for std_ctype_char_ {
    fn upcast(__p: Ptr<std_ctype_char_>) -> Ptr<std_ctype_base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<std_ctype_char_> for std_ctype_base {
    fn downcast(__p: Ptr<std_ctype_base>) -> Ptr<std_ctype_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base_1))
        })
    }
}
impl Polymorphic for std_ctype_char_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_ctype_char_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            ({ std_ctype_char_::classic_table() })
        });
        field!(this, owned_).write(if (!((table).is_null())) && (del) {
            (table).clone()
        } else {
            Ptr::<u16>::null()
        });
    }
    pub fn is_2(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: i8) -> bool {
        let this = this.const_cast();
        return (({ ((elem!(this.with(|__s| __s.table_.clone()), (c as u8)).read()) as i32) } & {
            (kinds as i32)
        }) != 0);
    }
    pub fn is_3(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut kinds: Ptr<u16>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        'loop_: while ({ (begin).clone() } != { (end).clone() }) {
            'for_body: {
                kinds.write(
                    (elem!(this.with(|__s| __s.table_.clone()), ((begin.read()) as u8)).read()),
                );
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
            && (!({ std_ctype_char_::is_2(LvalueRef::bind(this.clone()), kinds, (begin.read())) }))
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
            && ({ std_ctype_char_::is_2(LvalueRef::bind(this.clone()), kinds, (begin.read())) })
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub fn toupper_6(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return ({ std_ctype_char_::do_toupper_17_virtual(LvalueRef::bind(this.clone()), c) });
    }
    pub fn toupper_7(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return ({
            std_ctype_char_::do_toupper_18_virtual(LvalueRef::bind(this.clone()), begin, end)
        });
    }
    pub fn tolower_8(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return ({ std_ctype_char_::do_tolower_19_virtual(LvalueRef::bind(this.clone()), c) });
    }
    pub fn tolower_9(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return ({
            std_ctype_char_::do_tolower_20_virtual(LvalueRef::bind(this.clone()), begin, end)
        });
    }
    pub fn widen_10(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return ({ std_ctype_char_::do_widen_21_virtual(LvalueRef::bind(this.clone()), c) });
    }
    pub fn widen_11(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return ({
            std_ctype_char_::do_widen_22_virtual(LvalueRef::bind(this.clone()), begin, end, to)
        });
    }
    pub fn narrow_12(this: LvalueRef<Const<Self>>, mut c: i8, mut other: i8) -> i8 {
        let this = this.const_cast();
        return ({
            std_ctype_char_::do_narrow_23_virtual(LvalueRef::bind(this.clone()), c, other)
        });
    }
    pub fn narrow_13(
        this: LvalueRef<Const<Self>>,
        mut begin: Ptr<i8>,
        mut end: Ptr<i8>,
        mut other: i8,
        mut to: Ptr<i8>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        return ({
            std_ctype_char_::do_narrow_24_virtual(
                LvalueRef::bind(this.clone()),
                begin,
                end,
                other,
                to,
            )
        });
    }
    pub fn table(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return this.with(|__s| __s.table_.clone());
    }
    pub fn classic_table() -> Ptr<u16> {
        let _ = table_101.with(|_| ());
        return array_field_ptr!(table_101.with(|v| v.as_pointer()), masks);
    }
    fn do_toupper_17(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return if ((c as i32) >= (('a' as i8) as i32)) && ((c as i32) <= (('z' as i8) as i32)) {
            ((((c as i32) - (('a' as i8) as i32)) + (('A' as i8) as i32)) as i8)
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
        'loop_: while ({ (begin).clone() } != { (end).clone() }) {
            'for_body: {
                let __rhs = ({
                    std_ctype_char_::do_toupper_17_virtual(
                        LvalueRef::bind(this.clone()),
                        (begin.read()),
                    )
                });
                begin.write(__rhs);
            }
            begin.prefix_inc();
        }
        return end;
    }
    fn do_tolower_19(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return if ((c as i32) >= (('A' as i8) as i32)) && ((c as i32) <= (('Z' as i8) as i32)) {
            ((((c as i32) - (('A' as i8) as i32)) + (('a' as i8) as i32)) as i8)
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
        'loop_: while ({ (begin).clone() } != { (end).clone() }) {
            'for_body: {
                let __rhs = ({
                    std_ctype_char_::do_tolower_19_virtual(
                        LvalueRef::bind(this.clone()),
                        (begin.read()),
                    )
                });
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
        'loop_: while ({ (begin).clone() } != { (end).clone() }) {
            'for_body: {
                let __rhs = ({
                    std_ctype_char_::do_widen_21_virtual(
                        LvalueRef::bind(this.clone()),
                        (begin.read()),
                    )
                });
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
        'loop_: while ({ (begin).clone() } != { (end).clone() }) {
            'for_body: {
                let __rhs = ({
                    std_ctype_char_::do_narrow_23_virtual(
                        LvalueRef::bind(this.clone()),
                        (begin.read()),
                        other,
                    )
                });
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
        if !((this.with(|__s| __s.owned_.clone())).is_null()) {
            this.with(|__s| __s.owned_.clone()).delete();
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
libcc2rs::shared_static!(
    pub static id_19: Value<std_locale_id> = Rc::new(RefCell::new({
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
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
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
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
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
impl Upcast<std_ctype_char_> for std_ctype_byname_char_ {
    fn upcast(__p: Ptr<std_ctype_byname_char_>) -> Ptr<std_ctype_char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ctype_byname_char_> for std_ctype_char_ {
    fn downcast(__p: Ptr<std_ctype_char_>) -> Ptr<std_ctype_byname_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                std_ctype_byname_char_,
                __base
            ))
        })
    }
}
impl Upcast<std_locale_facet> for std_ctype_byname_char_ {
    fn upcast(__p: Ptr<std_ctype_byname_char_>) -> Ptr<std_locale_facet> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_ctype_byname_char_> for std_locale_facet {
    fn downcast(__p: Ptr<std_locale_facet>) -> Ptr<std_ctype_byname_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ))
        })
    }
}
impl Upcast<std_ctype_base> for std_ctype_byname_char_ {
    fn upcast(__p: Ptr<std_ctype_byname_char_>) -> Ptr<std_ctype_base> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base_1))
    }
}
impl Downcast<std_ctype_byname_char_> for std_ctype_base {
    fn downcast(__p: Ptr<std_ctype_base>) -> Ptr<std_ctype_byname_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ctype_char_>(offset_of_field!(std_ctype_char_, __base_1))
                .derived_ptr::<std_ctype_byname_char_>(offset_of_field!(
                    std_ctype_byname_char_,
                    __base
                ))
        })
    }
}
impl Polymorphic for std_ctype_byname_char_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_ctype_byname_char_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            temporary!(__tmp_44: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ctype_byname_char_::constructor_2(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_44 = Rc::new(RefCell::new({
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
            .write(({ __cpp2rust_is_classic_12(LvalueRef::bind((name).clone())) }));
        std___cpp2rust_ctype_table::constructor_1(field_ptr!(this, masks_));
        if !(this.with(|__s| __s.is_classic_)) {
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(
                    0,
                    LvalueRef::bind(field_ref!(this, name_).as_pointer())
                )
            );
            ({
                std___cpp2rust_ctype_table::use_c_library(LvalueRef::bind(field_ptr!(this, masks_)))
            });
            ({
                std_ctype_char_::__use_table(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    array_field_ptr!(field_ptr!(this, masks_), masks),
                )
            });
        }
    }
    fn do_toupper(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        if this.with(|__s| __s.is_classic_) {
            return ({
                std_ctype_char_::do_toupper_17(LvalueRef::bind(field_ptr!(this, __base)), c)
            });
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return (({
            let mut __tmp_45 = { ((c as u8) as i32) };
            if (0..=255).contains(&(__tmp_45)) {
                ((__tmp_45) as u8).to_ascii_uppercase() as i32
            } else {
                (__tmp_45)
            }
        }) as i8);
    }
    fn do_tolower(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        if this.with(|__s| __s.is_classic_) {
            return ({
                std_ctype_char_::do_tolower_19(LvalueRef::bind(field_ptr!(this, __base)), c)
            });
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(
                0,
                LvalueRef::bind(field_ref!(this, name_).as_pointer())
            )
        );
        return ((libcc2rs::ctype::tolower(((c as u8) as i32))) as i8);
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
pub fn __cpp2rust_widen_102(__return: Ptr<Vec<i8>>, mut text: Ptr<i8>) {
    let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_result = DestroyGuard::new(&result);
    'loop_: while (((text.read()) as i32) != (('\0' as i8) as i32)) {
        'for_body: {
            {
                let mut __tmp_46 = { ((text.read()) as i8) };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_46));
                    (*__b0).push(0)
                })
            };
        }
        text.prefix_inc();
    }
    __return.write((*result.borrow_mut()).take_chars());
    return;
}
pub fn __cpp2rust_from_locale_103(mut text: Ptr<i8>, result: LvalueRef<Vec<i8>>) {
    let result = result.as_pointer();
    {
        let __s = (text).to_c_bytes();
        result.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
}
pub fn __cpp2rust_character_104(mut text: Ptr<i8>, mut other: i8) -> i8 {
    let chars: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_chars = DestroyGuard::new(&chars);
    ({ __cpp2rust_from_locale_103((text).clone(), LvalueRef::bind(chars.as_pointer())) });
    return if (((*chars.borrow()).len() - 1) == 1_usize) {
        { (*chars.borrow())[0_usize] }
    } else {
        (other as i8)
    };
}
pub fn __cpp2rust_grouping_105(__return: Ptr<Vec<i8>>, mut grouping: Ptr<i8>) {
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
libcc2rs::shared_static!(
    pub static id_23: Value<std_locale_id> = Rc::new(RefCell::new({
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
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_locale_facet> for std_numpunct_char_ {
    fn upcast(__p: Ptr<std_numpunct_char_>) -> Ptr<std_locale_facet> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_numpunct_char_> for std_locale_facet {
    fn downcast(__p: Ptr<std_locale_facet>) -> Ptr<std_numpunct_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base))
        })
    }
}
impl Polymorphic for std_numpunct_char_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_numpunct_char_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        field!(this, point_).write(('.' as i8));
        field!(this, separator_).write((',' as i8));
        field!(this, grouping_).write(vec![0]);
    }
    pub fn decimal_point(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return ({ std_numpunct_char_::do_decimal_point_virtual(LvalueRef::bind(this.clone())) });
    }
    pub fn thousands_sep(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return ({ std_numpunct_char_::do_thousands_sep_virtual(LvalueRef::bind(this.clone())) });
    }
    pub fn grouping(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_numpunct_char_::do_grouping_virtual(LvalueRef::bind(this.clone()), __return.clone())
        });
        return;
    }
    pub fn truename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_numpunct_char_::do_truename_virtual(LvalueRef::bind(this.clone()), __return.clone())
        });
        return;
    }
    pub fn falsename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_numpunct_char_::do_falsename_virtual(
                LvalueRef::bind(this.clone()),
                __return.clone(),
            )
        });
        return;
    }
    fn do_decimal_point(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return this.with(|__s| __s.point_);
    }
    fn do_thousands_sep(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return this.with(|__s| __s.separator_);
    }
    fn do_grouping(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).grouping_).clone());
        return;
    }
    fn do_truename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({ __cpp2rust_widen_102(__return.clone(), Ptr::<i8>::from_string_literal(b"true")) });
        return;
    }
    fn do_falsename(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({ __cpp2rust_widen_102(__return.clone(), Ptr::<i8>::from_string_literal(b"false")) });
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
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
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
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
                        .clone(),
                ));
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
impl Upcast<std_numpunct_char_> for std_numpunct_byname_char_ {
    fn upcast(__p: Ptr<std_numpunct_byname_char_>) -> Ptr<std_numpunct_char_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_numpunct_byname_char_> for std_numpunct_char_ {
    fn downcast(__p: Ptr<std_numpunct_char_>) -> Ptr<std_numpunct_byname_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_numpunct_byname_char_>(offset_of_field!(
                std_numpunct_byname_char_,
                __base
            ))
        })
    }
}
impl Upcast<std_locale_facet> for std_numpunct_byname_char_ {
    fn upcast(__p: Ptr<std_numpunct_byname_char_>) -> Ptr<std_locale_facet> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_numpunct_byname_char_> for std_locale_facet {
    fn downcast(__p: Ptr<std_locale_facet>) -> Ptr<std_numpunct_byname_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_numpunct_char_>(offset_of_field!(std_numpunct_char_, __base))
                .derived_ptr::<std_numpunct_byname_char_>(offset_of_field!(
                    std_numpunct_byname_char_,
                    __base
                ))
        })
    }
}
impl Polymorphic for std_numpunct_byname_char_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_numpunct_byname_char_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        if !({ __cpp2rust_is_classic_12(LvalueRef::bind((name).clone())) }) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind((name).clone()))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind((name).clone()))
            );
            let __rhs = ({
                __cpp2rust_character_104(libcc2rs::c_nl_langinfo(((65536_u32) as i32)), ('.' as i8))
            });
            field!(field!(this, __base), point_).write(__rhs);
            let mut separator: Ptr<i8> = libcc2rs::c_nl_langinfo(((65537_u32) as i32));
            if (((separator.read()) as i32) != (('\0' as i8) as i32)) {
                let __rhs = ({ __cpp2rust_character_104((separator).clone(), (',' as i8)) });
                field!(field!(this, __base), separator_).write(__rhs);
                {
                    temporary!(__tmp_47: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        field!(field!(this, __base), grouping_).write(
                            (temporary!(
                                __tmp_47,
                                ({
                                    __cpp2rust_grouping_105(
                                        __tmp_47.as_pointer(),
                                        libcc2rs::c_nl_langinfo(((65538_u32) as i32)),
                                    )
                                })
                            ))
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
pub fn __cpp2rust_group_106(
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
        let mut i: usize = ((*digits.upgrade().deref()).len() - 1);
        'loop_: while (i > 0_usize) {
            'for_body: {
                let mut size: i8 = (index!(grouping, group).read());
                if ((size as i32) > 0) && ((size as i32) != 127) && (count == (size as i32)) {
                    reversed.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push((separator));
                        (*__b0).push(0)
                    });
                    count = 0;
                    if ({ (group).wrapping_add(1_usize) } < {
                        ((*grouping.upgrade().deref()).len() - 1)
                    }) {
                        group.prefix_inc();
                    }
                }
                {
                    let mut __tmp_48 = { (index!(digits, (i).wrapping_sub(1_usize)).read()) };
                    reversed.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push((__tmp_48));
                        (*__b0).push(0)
                    })
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_49: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_49 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_107(
                __return.clone(),
                ({ basic_string_rbegin_108(LvalueRef::bind(reversed.as_pointer())) }),
                ({ basic_string_rend_109(LvalueRef::bind(reversed.as_pointer())) }),
                LvalueRef::bind(__tmp_49.as_pointer()),
            )
        })
    };
    return;
}
pub fn __cpp2rust_check_groups_110(
    sizes: LvalueRef<Const<CxxVector<i32>>>,
    grouping: LvalueRef<Const<Vec<i8>>>,
) -> bool {
    let sizes = sizes.const_cast();
    let grouping = grouping.const_cast();
    let mut group: usize = 0_usize;
    {
        let mut i: usize = (*sizes.upgrade().deref()).size();
        'loop_: while (i > 0_usize) {
            'for_body: {
                let mut size: i8 = (index!(grouping, group).read());
                if ((size as i32) <= 0) || ((size as i32) == 127) {
                    return (i == 1_usize);
                }
                if if (i == 1_usize) {
                    ({ (({ (*sizes.upgrade().deref()).element((0_usize)) }).read()) } > {
                        (size as i32)
                    })
                } else {
                    ({
                        (({ (*sizes.upgrade().deref()).element(((i).wrapping_sub(1_usize))) })
                            .read())
                    } != { (size as i32) })
                } {
                    return false;
                }
                if ({ (group).wrapping_add(1_usize) } < {
                    ((*grouping.upgrade().deref()).len() - 1)
                }) {
                    group.prefix_inc();
                }
            }
            i.prefix_dec();
        }
    }
    return true;
}
pub fn __cpp2rust_put_111(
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
    let mut width: isize = ({ std_ios_base::width_11(LvalueRef::bind((stream).clone())) });
    let mut padding: usize = if ({ width } > { (((*text.upgrade().deref()).len() - 1) as isize) }) {
        (width as usize).wrapping_sub(((*text.upgrade().deref()).len() - 1))
    } else {
        0_usize
    };
    ({ std_ios_base::width_12(LvalueRef::bind((stream).clone()), 0_isize) });
    let mut adjust: std__Ios_Fmtflags = ({
        operator_bitand_35(
            ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
            (176 as std__Ios_Fmtflags),
        )
    });
    let mut before: usize = if ((adjust as i32) == ((32 as std__Ios_Fmtflags) as i32)) {
        ((*text.upgrade().deref()).len() - 1)
    } else {
        if ((adjust as i32) == ((16 as std__Ios_Fmtflags) as i32)) {
            prefix
        } else {
            0_usize
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } <= { ((*text.upgrade().deref()).len() - 1) }) {
            'for_body: {
                if (i == before) {
                    'loop_: while (padding > 0_usize) {
                        'for_body: {
                            std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind((( { std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , fill , ) ;
                            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(
                                LvalueRef::bind(out.as_pointer()),
                            );
                        }
                        padding.prefix_dec();
                    }
                }
                if ({ i } < { ((*text.upgrade().deref()).len() - 1) }) {
                    std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind((( { std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , ( index!(text, i ) .read() ) , ) ;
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
libcc2rs::shared_static!(
    pub static id_21: Value<std_locale_id> = Rc::new(RefCell::new({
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
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
                if __type
                    == ::std::any::TypeId::of::<
                        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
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
impl Upcast<std_locale_facet>
    for std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___
{
    fn upcast(
        __p: Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
    ) -> Ptr<std_locale_facet> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>
    for std_locale_facet
{
    fn downcast(
        __p: Ptr<std_locale_facet>,
    ) -> Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___, __base)))
    }
}
impl Polymorphic for std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
    pub fn put_3(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        return ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , )
        });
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
        if ((({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (1 as std__Ios_Fmtflags),
            )
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32))
        {
            return ({
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , ( value as i64 ) , )
            });
        }
        let names: Ptr<std_numpunct_char_> = ({
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        return {
            temporary!(__tmp_50: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_50,
                    if value {
                        ({
                            std_numpunct_char_::truename(
                                LvalueRef::bind((names).clone()),
                                __tmp_50.as_pointer(),
                            )
                        });
                    } else {
                        ({
                            std_numpunct_char_::falsename(
                                LvalueRef::bind((names).clone()),
                                __tmp_50.as_pointer(),
                            )
                        });
                    }
                );
                __cpp2rust_put_111(
                    out,
                    LvalueRef::bind((stream).clone()),
                    fill,
                    LvalueRef::bind(__tmp_50.as_pointer()),
                    0_usize,
                )
            })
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
        return ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
            )
        });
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
        return ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
            )
        });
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
        return ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
                Ptr::<i8>::from_string_literal(b""),
            )
        });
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
        return ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                value,
                Ptr::<i8>::from_string_literal(b""),
            )
        });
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
        return ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_23_double ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , Ptr::<i8 >::from_string_literal(b"" ) , )
        });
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
        return ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_23_long_double ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , value , Ptr::<i8 >::from_string_literal(b"L" ) , )
        });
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
            ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) });
        ({
            std_ios_base::flags_5(
                LvalueRef::bind((stream).clone()),
                ({
                    operator_bitor_36(
                        ({
                            operator_bitor_36(
                                ({
                                    operator_bitand_35(
                                        flags,
                                        ({
                                            operator_bitnot_37(
                                                ({
                                                    operator_bitor_36(
                                                        (74 as std__Ios_Fmtflags),
                                                        (16384 as std__Ios_Fmtflags),
                                                    )
                                                }),
                                            )
                                        }),
                                    )
                                }),
                                (8 as std__Ios_Fmtflags),
                            )
                        }),
                        (512 as std__Ios_Fmtflags),
                    )
                }),
            )
        });
        out = ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                (out).clone(),
                LvalueRef::bind((stream).clone()),
                fill,
                (value.to_int() as u64),
                Ptr::<i8>::from_string_literal(b""),
            )
        });
        ({ std_ios_base::flags_5(LvalueRef::bind((stream).clone()), flags) });
        return out;
    }
    fn __has(stream: LvalueRef<std_ios_base>, mut flag: std__Ios_Fmtflags) -> bool {
        let stream = stream.as_pointer();
        return ((({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                flag,
            )
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32));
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
        let mut base: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (74 as std__Ios_Fmtflags),
            )
        });
        if ((base as i32) == ((64 as std__Ios_Fmtflags) as i32))
            || ((base as i32) == ((8 as std__Ios_Fmtflags) as i32))
        {
            return ({
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , ( { std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__to_unsigned ( value , ) } ) , Ptr::<i8 >::from_string_literal(b"" ) , )
            });
        }
        let mut magnitude: u64 = (value as u64);
        if (value < 0_i64) {
            return ({
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this.clone()) , out , LvalueRef ::bind ( (stream ).clone() ) , fill , ( 0_u64 ) . wrapping_sub ( magnitude ) , Ptr::<i8 >::from_string_literal(b"-" ) , )
            });
        }
        return ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this.clone()),
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                magnitude,
                if ({
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                        LvalueRef::bind((stream).clone()),
                        (2048 as std__Ios_Fmtflags),
                    )
                }) {
                    Ptr::<i8>::from_string_literal(b"+")
                } else {
                    Ptr::<i8>::from_string_literal(b"")
                },
            )
        });
    }
    fn __to_unsigned(mut value: i64) -> u64 {
        return (value as u64);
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
        let mut base: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (74 as std__Ios_Fmtflags),
            )
        });
        let mut upper: bool = ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                (16384 as std__Ios_Fmtflags),
            )
        });
        let mut radix: u32 = (if ((base as i32) == ((64 as std__Ios_Fmtflags) as i32)) {
            8
        } else {
            if ((base as i32) == ((8 as std__Ios_Fmtflags) as i32)) {
                16
            } else {
                10
            }
        } as u32);
        object!(prefix, (Vec<i8>), |prefix| ({
            __cpp2rust_widen_102(prefix.clone(), (sign).clone())
        }));
        let mut has_base: bool = (value != 0_u64)
            && ({
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                    LvalueRef::bind((stream).clone()),
                    (512 as std__Ios_Fmtflags),
                )
            });
        if (has_base) && (radix == 16_u32) {
            {
                temporary!(__tmp_51: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*prefix.borrow_mut()) = (temporary!(
                        __tmp_51,
                        ({
                            __cpp2rust_widen_102(
                                __tmp_51.as_pointer(),
                                if upper {
                                    Ptr::<i8>::from_string_literal(b"0X")
                                } else {
                                    Ptr::<i8>::from_string_literal(b"0x")
                                },
                            )
                        })
                    ))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
                }
            };
        }
        let reversed: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_reversed = DestroyGuard::new(&reversed);
        let mut __do_while = true;
        'loop_: while __do_while || (value != 0_u64) {
            __do_while = false;
            let mut digit: u32 = (((value).wrapping_rem((radix as u64))) as u32);
            {
                let mut __tmp_52 = {
                    (if (digit < 10_u32) {
                        (('0' as i8) as u32).wrapping_add(digit)
                    } else {
                        ((if upper { ('A' as i8) } else { ('a' as i8) }) as u32)
                            .wrapping_add(((digit).wrapping_sub(10_u32)))
                    } as i8)
                };
                reversed.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_52));
                    (*__b0).push(0)
                })
            };
            value = { (value).wrapping_div((radix as u64)) };
        }
        object!(digits, (Vec<i8>), |digits| {
            temporary!(__tmp_53: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_53 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_107(
                    digits.clone(),
                    ({ basic_string_rbegin_108(LvalueRef::bind(reversed.as_pointer())) }),
                    ({ basic_string_rend_109(LvalueRef::bind(reversed.as_pointer())) }),
                    LvalueRef::bind(__tmp_53.as_pointer()),
                )
            })
        });
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        {
            temporary!(__tmp_55: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                (*digits.borrow_mut()) = (temporary!(
                    __tmp_54,
                    ({
                        temporary!(
                            __tmp_55,
                            ({
                                std_numpunct_char_::grouping(
                                    LvalueRef::bind((marks).clone()),
                                    __tmp_55.as_pointer(),
                                )
                            })
                        );
                        __cpp2rust_group_106(
                            __tmp_54.as_pointer(),
                            LvalueRef::bind(digits.as_pointer()),
                            ({
                                std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone()))
                            }),
                            LvalueRef::bind(__tmp_55.as_pointer()),
                        )
                    })
                ))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
            }
        };
        if (has_base) && (radix == 8_u32) {
            {
                temporary!(__tmp_56: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        temporary!(
                            __tmp_56,
                            Constructor::construct(
                                (__tmp_56.as_pointer()),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    (digits.decay())
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_112(
                            __v.as_pointer(),
                            LvalueRef::bind(digits.as_pointer()),
                            ParameterObject::bind(__tmp_56.as_pointer()),
                            (('0' as i8) as i8),
                        )
                    });
                }
            };
        }
        return {
            temporary!(__tmp_57: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_57 = Rc::new(RefCell::new({
                        let mut __s = ({ (*prefix.borrow()).clone() });
                        __s.append_chars((*digits.borrow()).chars());
                        __s
                    }))
                );
                __cpp2rust_put_111(
                    out,
                    LvalueRef::bind((stream).clone()),
                    fill,
                    LvalueRef::bind(__tmp_57.as_pointer()),
                    { ((*prefix.borrow()).len() - 1) },
                )
            })
        };
    }
    fn __put_float_23_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
        mut length: Ptr<i8>,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut kind: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (260 as std__Ios_Fmtflags),
            )
        });
        let mut upper: bool = ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                (16384 as std__Ios_Fmtflags),
            )
        });
        let mut is_hex: bool = ((kind as i32) == ((260 as std__Ios_Fmtflags) as i32));
        let format: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"%")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_format = DestroyGuard::new(&format);
        if ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                (2048 as std__Ios_Fmtflags),
            )
        }) {
            {
                (*format.borrow_mut()).append_chars(&[('+' as i8)]);
            };
        }
        if ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                (1024 as std__Ios_Fmtflags),
            )
        }) {
            {
                (*format.borrow_mut()).append_chars(&[('#' as i8)]);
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
            let mut __tmp_58 = {
                if is_hex {
                    (if upper { ('A' as i8) } else { ('a' as i8) })
                } else {
                    if ((kind as i32) == ((4 as std__Ios_Fmtflags) as i32)) {
                        (if upper { ('F' as i8) } else { ('f' as i8) })
                    } else {
                        if ((kind as i32) == ((256 as std__Ios_Fmtflags) as i32)) {
                            (if upper { ('E' as i8) } else { ('e' as i8) })
                        } else {
                            (if upper { ('G' as i8) } else { ('g' as i8) })
                        }
                    }
                }
            };
            (*format.borrow_mut()).append_chars(&[(__tmp_58)]);
        };
        let mut precision: i32 =
            (({ std_ios_base::precision_9(LvalueRef::bind((stream).clone())) }) as i32);
        let mut size: i32 = if is_hex {
            {
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (0_usize) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (0_usize) - 1);
                    (Ptr::<i8>::null()).write_c_bytes(&__b[..__n]);
                    elem!((Ptr::<i8>::null()), __n).write(0);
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
                    elem!((Ptr::<i8>::null()), __n).write(0);
                }
                __b.len() as i32
            }
        };
        object!(mut text, (CxxVector<i8>), |text| CxxVector::construct(
            (text),
            (((size as usize).wrapping_add(1_usize)),)
        ));
        if is_hex {
            {
                let mut __tmp_59 = { (text).data() };
                let mut __tmp_60 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (__tmp_60) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_60) - 1);
                    (__tmp_59).write_c_bytes(&__b[..__n]);
                    elem!((__tmp_59), __n).write(0);
                }
                __b.len() as i32
            };
        } else {
            {
                let mut __tmp_61 = { (text).data() };
                let mut __tmp_62 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (__tmp_62) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_62) - 1);
                    (__tmp_61).write_c_bytes(&__b[..__n]);
                    elem!((__tmp_61), __n).write(0);
                }
                __b.len() as i32
            };
        }
        let mut next: usize = 0_usize;
        let mut end: usize = (size as usize);
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        if ((((text).element((0_usize)).read()) as i32) == (('-' as i8) as i32))
            || ((((text).element((0_usize)).read()) as i32) == (('+' as i8) as i32))
        {
            {
                let mut __tmp_63 = { (((text).element((next)).read()) as i8) };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_63));
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        if (is_hex)
            && ((end).wrapping_sub(next) > 2_usize)
            && ((((text).element((next)).read()) as i32) == (('0' as i8) as i32))
            && (((((text).element(((next).wrapping_add(1_usize))).read()) as i32)
                == (('x' as i8) as i32))
                || ((((text).element(((next).wrapping_add(1_usize))).read()) as i32)
                    == (('X' as i8) as i32)))
        {
            {
                let mut __tmp_64 = { (((text).element((next)).read()) as i8) };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_64));
                    (*__b0).push(0)
                })
            };
            {
                let mut __tmp_65 =
                    { (((text).element(((next).wrapping_add(1_usize))).read()) as i8) };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_65));
                    (*__b0).push(0)
                })
            };
            next = { (next).wrapping_add(2_usize) };
        }
        let mut prefix: usize = ((*result.borrow()).len() - 1);
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let digits: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_digits = DestroyGuard::new(&digits);
        'loop_: while (next < end)
            && ((((text).element((next)).read()) as i32) >= (('0' as i8) as i32))
            && ((((text).element((next)).read()) as i32) <= (('9' as i8) as i32))
        {
            {
                let mut __tmp_66 = { (((text).element((next)).read()) as i8) };
                digits.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_66));
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_68: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_67 = {
                    if is_hex {
                        (*digits.borrow()).clone()
                    } else {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            ({
                                temporary!(
                                    __tmp_68,
                                    ({
                                        std_numpunct_char_::grouping(
                                            LvalueRef::bind((marks).clone()),
                                            __tmp_68.as_pointer(),
                                        )
                                    })
                                );
                                __cpp2rust_group_106(
                                    __v.as_pointer(),
                                    LvalueRef::bind(digits.as_pointer()),
                                    ({
                                        std_numpunct_char_::thousands_sep(LvalueRef::bind(
                                            (marks).clone(),
                                        ))
                                    }),
                                    LvalueRef::bind(__tmp_68.as_pointer()),
                                )
                            });
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                };
                (*result.borrow_mut()).append_chars((__tmp_67).chars());
            }
        };
        if (next < end)
            && (!((*digits.borrow()).len() <= 1))
            && ((((text).element((next)).read()) as i32) != (('e' as i8) as i32))
            && ((((text).element((next)).read()) as i32) != (('E' as i8) as i32))
            && ((((text).element((next)).read()) as i32) != (('p' as i8) as i32))
            && ((((text).element((next)).read()) as i32) != (('P' as i8) as i32))
        {
            {
                let mut __tmp_69 =
                    { ({ std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) }) };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_69));
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        'loop_: while (next < end) {
            'for_body: {
                {
                    let mut __tmp_70 = { (((text).element((next)).read()) as i8) };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push((__tmp_70));
                        (*__b0).push(0)
                    })
                };
            }
            next.prefix_inc();
        }
        return ({
            __cpp2rust_put_111(
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                LvalueRef::bind(result.as_pointer()),
                prefix,
            )
        });
    }
    fn __put_float_23_long_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i8,
        mut value: f64,
        mut length: Ptr<i8>,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.const_cast();
        let stream = stream.as_pointer();
        let mut kind: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (260 as std__Ios_Fmtflags),
            )
        });
        let mut upper: bool = ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                (16384 as std__Ios_Fmtflags),
            )
        });
        let mut is_hex: bool = ((kind as i32) == ((260 as std__Ios_Fmtflags) as i32));
        let format: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"%")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_format = DestroyGuard::new(&format);
        if ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                (2048 as std__Ios_Fmtflags),
            )
        }) {
            {
                (*format.borrow_mut()).append_chars(&[('+' as i8)]);
            };
        }
        if ({
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind((stream).clone()),
                (1024 as std__Ios_Fmtflags),
            )
        }) {
            {
                (*format.borrow_mut()).append_chars(&[('#' as i8)]);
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
            let mut __tmp_71 = {
                if is_hex {
                    (if upper { ('A' as i8) } else { ('a' as i8) })
                } else {
                    if ((kind as i32) == ((4 as std__Ios_Fmtflags) as i32)) {
                        (if upper { ('F' as i8) } else { ('f' as i8) })
                    } else {
                        if ((kind as i32) == ((256 as std__Ios_Fmtflags) as i32)) {
                            (if upper { ('E' as i8) } else { ('e' as i8) })
                        } else {
                            (if upper { ('G' as i8) } else { ('g' as i8) })
                        }
                    }
                }
            };
            (*format.borrow_mut()).append_chars(&[(__tmp_71)]);
        };
        let mut precision: i32 =
            (({ std_ios_base::precision_9(LvalueRef::bind((stream).clone())) }) as i32);
        let mut size: i32 = if is_hex {
            {
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (0_usize) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (0_usize) - 1);
                    (Ptr::<i8>::null()).write_c_bytes(&__b[..__n]);
                    elem!((Ptr::<i8>::null()), __n).write(0);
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
                    elem!((Ptr::<i8>::null()), __n).write(0);
                }
                __b.len() as i32
            }
        };
        object!(mut text, (CxxVector<i8>), |text| CxxVector::construct(
            (text),
            (((size as usize).wrapping_add(1_usize)),)
        ));
        if is_hex {
            {
                let mut __tmp_72 = { (text).data() };
                let mut __tmp_73 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (__tmp_73) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_73) - 1);
                    (__tmp_72).write_c_bytes(&__b[..__n]);
                    elem!((__tmp_72), __n).write(0);
                }
                __b.len() as i32
            };
        } else {
            {
                let mut __tmp_74 = { (text).data() };
                let mut __tmp_75 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (__tmp_75) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_75) - 1);
                    (__tmp_74).write_c_bytes(&__b[..__n]);
                    elem!((__tmp_74), __n).write(0);
                }
                __b.len() as i32
            };
        }
        let mut next: usize = 0_usize;
        let mut end: usize = (size as usize);
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        if ((((text).element((0_usize)).read()) as i32) == (('-' as i8) as i32))
            || ((((text).element((0_usize)).read()) as i32) == (('+' as i8) as i32))
        {
            {
                let mut __tmp_76 = { (((text).element((next)).read()) as i8) };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_76));
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        if (is_hex)
            && ((end).wrapping_sub(next) > 2_usize)
            && ((((text).element((next)).read()) as i32) == (('0' as i8) as i32))
            && (((((text).element(((next).wrapping_add(1_usize))).read()) as i32)
                == (('x' as i8) as i32))
                || ((((text).element(((next).wrapping_add(1_usize))).read()) as i32)
                    == (('X' as i8) as i32)))
        {
            {
                let mut __tmp_77 = { (((text).element((next)).read()) as i8) };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_77));
                    (*__b0).push(0)
                })
            };
            {
                let mut __tmp_78 =
                    { (((text).element(((next).wrapping_add(1_usize))).read()) as i8) };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_78));
                    (*__b0).push(0)
                })
            };
            next = { (next).wrapping_add(2_usize) };
        }
        let mut prefix: usize = ((*result.borrow()).len() - 1);
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        let digits: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_digits = DestroyGuard::new(&digits);
        'loop_: while (next < end)
            && ((((text).element((next)).read()) as i32) >= (('0' as i8) as i32))
            && ((((text).element((next)).read()) as i32) <= (('9' as i8) as i32))
        {
            {
                let mut __tmp_79 = { (((text).element((next)).read()) as i8) };
                digits.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_79));
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_81: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_80 = {
                    if is_hex {
                        (*digits.borrow()).clone()
                    } else {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            ({
                                temporary!(
                                    __tmp_81,
                                    ({
                                        std_numpunct_char_::grouping(
                                            LvalueRef::bind((marks).clone()),
                                            __tmp_81.as_pointer(),
                                        )
                                    })
                                );
                                __cpp2rust_group_106(
                                    __v.as_pointer(),
                                    LvalueRef::bind(digits.as_pointer()),
                                    ({
                                        std_numpunct_char_::thousands_sep(LvalueRef::bind(
                                            (marks).clone(),
                                        ))
                                    }),
                                    LvalueRef::bind(__tmp_81.as_pointer()),
                                )
                            });
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                };
                (*result.borrow_mut()).append_chars((__tmp_80).chars());
            }
        };
        if (next < end)
            && (!((*digits.borrow()).len() <= 1))
            && ((((text).element((next)).read()) as i32) != (('e' as i8) as i32))
            && ((((text).element((next)).read()) as i32) != (('E' as i8) as i32))
            && ((((text).element((next)).read()) as i32) != (('p' as i8) as i32))
            && ((((text).element((next)).read()) as i32) != (('P' as i8) as i32))
        {
            {
                let mut __tmp_82 =
                    { ({ std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) }) };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_82));
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        'loop_: while (next < end) {
            'for_body: {
                {
                    let mut __tmp_83 = { (((text).element((next)).read()) as i8) };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push((__tmp_83));
                        (*__b0).push(0)
                    })
                };
            }
            next.prefix_inc();
        }
        return ({
            __cpp2rust_put_111(
                out,
                LvalueRef::bind((stream).clone()),
                fill,
                LvalueRef::bind(result.as_pointer()),
                prefix,
            )
        });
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
libcc2rs::shared_static!(
    pub static id_25: Value<std_locale_id> = Rc::new(RefCell::new({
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
            if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
                if __type
                    == ::std::any::TypeId::of::<
                        std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std_locale_facet>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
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
impl Upcast<std_locale_facet>
    for std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___
{
    fn upcast(
        __p: Ptr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
    ) -> Ptr<std_locale_facet> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>
    for std_locale_facet
{
    fn downcast(
        __p: Ptr<std_locale_facet>,
    ) -> Ptr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>(offset_of_field!(std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___, __base)))
    }
}
impl Polymorphic for std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        return ({
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_15_virtual ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        });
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
        if ((({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (1 as std__Ios_Fmtflags),
            )
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32))
        {
            let number: Value<i64> = Rc::new(RefCell::new((-1_i32 as i64)));
            MoveAssignable::move_assign((in_ .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::do_get_15_virtual ( LvalueRef::bind(this.clone()) , { ((*in_.borrow()) ).clone()  } , { ((*end.borrow()) ).clone()  } , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( number .as_pointer() ) , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
            value.write({ ((*number.borrow()) != 0_i64) });
            if ((*number.borrow()) != 0_i64) && ((*number.borrow()) != 1_i64) {
                let __rhs = ({
                    operator_bitor_43(
                        (4 as std__Ios_Iostate),
                        ({ operator_bitand_42((state.read()), (2 as std__Ios_Iostate)) }),
                    )
                });
                state.write(__rhs);
            }
            return (*in_.borrow()).clone();
        }
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(yes, (Vec<i8>), |yes| ({
            std_numpunct_char_::truename(LvalueRef::bind((marks).clone()), yes.clone())
        }));
        object!(no, (Vec<i8>), |no| ({
            std_numpunct_char_::falsename(LvalueRef::bind((marks).clone()), no.clone())
        }));
        let mut may_be_yes: bool = true;
        let mut may_be_no: bool = true;
        let mut n: usize = 0_usize;
        'loop_: while ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            let mut c: i8 = ({
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            });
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
            if ((!(may_be_yes)) || (n == ((*yes.borrow()).len() - 1)))
                && ((!(may_be_no)) || (n == ((*no.borrow()).len() - 1)))
            {
                break;
            }
        }
        let mut is_yes: bool = (may_be_yes) && (n == ((*yes.borrow()).len() - 1)) && (n != 0_usize);
        let mut is_no: bool = (may_be_no) && (n == ((*no.borrow()).len() - 1)) && (n != 0_usize);
        value.write((is_yes) && (!(is_no)));
        state.write(if ((is_yes as i32) != (is_no as i32)) {
            goodbit_69.with(|rc| *rc.borrow())
        } else {
            failbit_68.with(|rc| *rc.borrow())
        });
        if ({
            operator_eq_86(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            operator_bitor_assign_44(LvalueRef::bind((state).clone()), (2 as std__Ios_Iostate));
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
        return ({
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_long ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        });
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
        return ({
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_long_long ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        });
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
        return ({
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_short ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        });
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
        return ({
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_int ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        });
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
        return ({
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_long ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        });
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
        return ({
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_long_long ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        });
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
        return ({
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_float_30_float ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        });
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
        return ({
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_float_30_double ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        });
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
        return ({
            std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_float_30_long_double ( LvalueRef::bind(this.clone()) , in_ , end , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( (value ).clone() ) , )
        });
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
            ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) });
        ({
            std_ios_base::flags_5(
                LvalueRef::bind((stream).clone()),
                ({
                    operator_bitor_36(
                        ({
                            operator_bitand_35(
                                flags,
                                ({ operator_bitnot_37((74 as std__Ios_Fmtflags)) }),
                            )
                        }),
                        (8 as std__Ios_Fmtflags),
                    )
                }),
            )
        });
        let address: Value<u64> = Rc::new(RefCell::new(0_u64));
        MoveAssignable::move_assign((in_ .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__get_integer_26_unsigned_long ( LvalueRef::bind(this.clone()) , { ((*in_.borrow()) ).clone()  } , (end ).clone() , LvalueRef ::bind ( (stream ).clone() ) , LvalueRef ::bind ( (state ).clone() ) , LvalueRef ::bind ( address .as_pointer() ) , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
        ({ std_ios_base::flags_5(LvalueRef::bind((stream).clone()), flags) });
        value.write({ <AnyPtr>::from_int((*address.borrow()) as usize) });
        return (*in_.borrow()).clone();
    }
    fn __digit(mut c: i8) -> i32 {
        if ((c as i32) >= ((('0' as i8) as i8) as i32))
            && ((c as i32) <= ((('9' as i8) as i8) as i32))
        {
            return ((c as i32) - ((('0' as i8) as i8) as i32));
        }
        if ((c as i32) >= ((('a' as i8) as i8) as i32))
            && ((c as i32) <= ((('f' as i8) as i8) as i32))
        {
            return (((c as i32) - ((('a' as i8) as i8) as i32)) + 10);
        }
        if ((c as i32) >= ((('A' as i8) as i8) as i32))
            && ((c as i32) <= ((('F' as i8) as i8) as i32))
        {
            return (((c as i32) - ((('A' as i8) as i8) as i32)) + 10);
        }
        return 99;
    }
    fn __parse_27(mut text: Ptr<i8>, mut end: Ptr<Ptr<i8>>, value: LvalueRef<f32>) {
        let value = value.as_pointer();
        let __rhs = libcc2rs::c_strtof(((text).clone()), ((end).clone()));
        value.write(__rhs);
    }
    fn __parse_28(mut text: Ptr<i8>, mut end: Ptr<Ptr<i8>>, value: LvalueRef<f64>) {
        let value = value.as_pointer();
        let __rhs = libcc2rs::c_strtod(((text).clone()), ((end).clone()));
        value.write(__rhs);
    }
    fn __parse_29(mut text: Ptr<i8>, mut end: Ptr<Ptr<i8>>, value: LvalueRef<f64>) {
        let value = value.as_pointer();
        let __rhs = libcc2rs::c_strtod(((text).clone()), ((end).clone()));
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
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, (Vec<i8>), |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut separator: i8 =
            ({ std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) });
        let mut basefield: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (74 as std__Ios_Fmtflags),
            )
        });
        let mut base: i32 = if ((basefield as i32) == ((64 as std__Ios_Fmtflags) as i32)) {
            8
        } else {
            if ((basefield as i32) == ((8 as std__Ios_Fmtflags) as i32)) {
                16
            } else {
                if ((basefield as i32) == (((0) as std__Ios_Fmtflags) as i32)) {
                    0
                } else {
                    10
                }
            }
        };
        let mut negative: bool = false;
        if ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            let mut c: i8 = ({
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            });
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (((*grouping.borrow()).len() <= 1) || ((c as i32) != (separator as i32)))
            {
                negative = ((c as i32) == ((('-' as i8) as i8) as i32));
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_87(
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
        {
            any = true;
            group = 1;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_87(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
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
                group = 0;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if (base == 0) {
                base = 8;
            }
        }
        if (base == 0) {
            base = 10;
        }
        let mut is_signed: bool = true;
        let mut max: u64 = ((<i64>::MAX) as u64);
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, (CxxVector<i32>), |groups| CxxVector::construct(
            (groups.clone()),
            ()
        ));
        'loop_: while ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            'for_body: {
                let mut c: i8 = ({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                });
                if (!((*grouping.borrow()).len() <= 1)) && ((c as i32) == (separator as i32)) {
                    if (group == 0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    group = 0;
                    break 'for_body;
                }
                let mut digit: i32 = ({
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                });
                if (digit >= base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number > ((limit).wrapping_sub((digit as u64))).wrapping_div((base as u64))) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul((base as u64))).wrapping_add((digit as u64));
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
            if !({
                __cpp2rust_check_groups_110(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write((4 as std__Ios_Iostate));
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_i64);
            state.write((4 as std__Ios_Iostate));
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <i64>::MIN
            } else {
                <i64>::MAX
            };
            value.write(__rhs);
            state.write((4 as std__Ios_Iostate));
        } else {
            value.write(
                (if negative {
                    (0_u64).wrapping_sub(number)
                } else {
                    number
                } as i64),
            );
        }
        if ({
            operator_eq_86(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            operator_bitor_assign_44(LvalueRef::bind((state).clone()), (2 as std__Ios_Iostate));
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
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, (Vec<i8>), |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut separator: i8 =
            ({ std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) });
        let mut basefield: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (74 as std__Ios_Fmtflags),
            )
        });
        let mut base: i32 = if ((basefield as i32) == ((64 as std__Ios_Fmtflags) as i32)) {
            8
        } else {
            if ((basefield as i32) == ((8 as std__Ios_Fmtflags) as i32)) {
                16
            } else {
                if ((basefield as i32) == (((0) as std__Ios_Fmtflags) as i32)) {
                    0
                } else {
                    10
                }
            }
        };
        let mut negative: bool = false;
        if ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            let mut c: i8 = ({
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            });
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (((*grouping.borrow()).len() <= 1) || ((c as i32) != (separator as i32)))
            {
                negative = ((c as i32) == ((('-' as i8) as i8) as i32));
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_87(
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
        {
            any = true;
            group = 1;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_87(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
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
                group = 0;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if (base == 0) {
                base = 8;
            }
        }
        if (base == 0) {
            base = 10;
        }
        let mut is_signed: bool = true;
        let mut max: u64 = ((<i64>::MAX) as u64);
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, (CxxVector<i32>), |groups| CxxVector::construct(
            (groups.clone()),
            ()
        ));
        'loop_: while ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            'for_body: {
                let mut c: i8 = ({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                });
                if (!((*grouping.borrow()).len() <= 1)) && ((c as i32) == (separator as i32)) {
                    if (group == 0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    group = 0;
                    break 'for_body;
                }
                let mut digit: i32 = ({
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                });
                if (digit >= base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number > ((limit).wrapping_sub((digit as u64))).wrapping_div((base as u64))) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul((base as u64))).wrapping_add((digit as u64));
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
            if !({
                __cpp2rust_check_groups_110(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write((4 as std__Ios_Iostate));
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_i64);
            state.write((4 as std__Ios_Iostate));
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <i64>::MIN
            } else {
                <i64>::MAX
            };
            value.write(__rhs);
            state.write((4 as std__Ios_Iostate));
        } else {
            value.write(
                (if negative {
                    (0_u64).wrapping_sub(number)
                } else {
                    number
                } as i64),
            );
        }
        if ({
            operator_eq_86(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            operator_bitor_assign_44(LvalueRef::bind((state).clone()), (2 as std__Ios_Iostate));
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
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, (Vec<i8>), |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut separator: i8 =
            ({ std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) });
        let mut basefield: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (74 as std__Ios_Fmtflags),
            )
        });
        let mut base: i32 = if ((basefield as i32) == ((64 as std__Ios_Fmtflags) as i32)) {
            8
        } else {
            if ((basefield as i32) == ((8 as std__Ios_Fmtflags) as i32)) {
                16
            } else {
                if ((basefield as i32) == (((0) as std__Ios_Fmtflags) as i32)) {
                    0
                } else {
                    10
                }
            }
        };
        let mut negative: bool = false;
        if ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            let mut c: i8 = ({
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            });
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (((*grouping.borrow()).len() <= 1) || ((c as i32) != (separator as i32)))
            {
                negative = ((c as i32) == ((('-' as i8) as i8) as i32));
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_87(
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
        {
            any = true;
            group = 1;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_87(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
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
                group = 0;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if (base == 0) {
                base = 8;
            }
        }
        if (base == 0) {
            base = 10;
        }
        let mut is_signed: bool = false;
        let mut max: u64 = ((<u16>::MAX) as u64);
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, (CxxVector<i32>), |groups| CxxVector::construct(
            (groups.clone()),
            ()
        ));
        'loop_: while ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            'for_body: {
                let mut c: i8 = ({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                });
                if (!((*grouping.borrow()).len() <= 1)) && ((c as i32) == (separator as i32)) {
                    if (group == 0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    group = 0;
                    break 'for_body;
                }
                let mut digit: i32 = ({
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                });
                if (digit >= base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number > ((limit).wrapping_sub((digit as u64))).wrapping_div((base as u64))) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul((base as u64))).wrapping_add((digit as u64));
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
            if !({
                __cpp2rust_check_groups_110(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write((4 as std__Ios_Iostate));
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_u16);
            state.write((4 as std__Ios_Iostate));
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <u16>::MIN
            } else {
                <u16>::MAX
            };
            value.write(__rhs);
            state.write((4 as std__Ios_Iostate));
        } else {
            value.write(
                (if negative {
                    (0_u64).wrapping_sub(number)
                } else {
                    number
                } as u16),
            );
        }
        if ({
            operator_eq_86(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            operator_bitor_assign_44(LvalueRef::bind((state).clone()), (2 as std__Ios_Iostate));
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
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, (Vec<i8>), |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut separator: i8 =
            ({ std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) });
        let mut basefield: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (74 as std__Ios_Fmtflags),
            )
        });
        let mut base: i32 = if ((basefield as i32) == ((64 as std__Ios_Fmtflags) as i32)) {
            8
        } else {
            if ((basefield as i32) == ((8 as std__Ios_Fmtflags) as i32)) {
                16
            } else {
                if ((basefield as i32) == (((0) as std__Ios_Fmtflags) as i32)) {
                    0
                } else {
                    10
                }
            }
        };
        let mut negative: bool = false;
        if ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            let mut c: i8 = ({
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            });
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (((*grouping.borrow()).len() <= 1) || ((c as i32) != (separator as i32)))
            {
                negative = ((c as i32) == ((('-' as i8) as i8) as i32));
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_87(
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
        {
            any = true;
            group = 1;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_87(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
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
                group = 0;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if (base == 0) {
                base = 8;
            }
        }
        if (base == 0) {
            base = 10;
        }
        let mut is_signed: bool = false;
        let mut max: u64 = ((<u32>::MAX) as u64);
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, (CxxVector<i32>), |groups| CxxVector::construct(
            (groups.clone()),
            ()
        ));
        'loop_: while ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            'for_body: {
                let mut c: i8 = ({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                });
                if (!((*grouping.borrow()).len() <= 1)) && ((c as i32) == (separator as i32)) {
                    if (group == 0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    group = 0;
                    break 'for_body;
                }
                let mut digit: i32 = ({
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                });
                if (digit >= base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number > ((limit).wrapping_sub((digit as u64))).wrapping_div((base as u64))) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul((base as u64))).wrapping_add((digit as u64));
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
            if !({
                __cpp2rust_check_groups_110(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write((4 as std__Ios_Iostate));
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_u32);
            state.write((4 as std__Ios_Iostate));
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <u32>::MIN
            } else {
                <u32>::MAX
            };
            value.write(__rhs);
            state.write((4 as std__Ios_Iostate));
        } else {
            value.write(
                (if negative {
                    (0_u64).wrapping_sub(number)
                } else {
                    number
                } as u32),
            );
        }
        if ({
            operator_eq_86(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            operator_bitor_assign_44(LvalueRef::bind((state).clone()), (2 as std__Ios_Iostate));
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
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, (Vec<i8>), |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut separator: i8 =
            ({ std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) });
        let mut basefield: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (74 as std__Ios_Fmtflags),
            )
        });
        let mut base: i32 = if ((basefield as i32) == ((64 as std__Ios_Fmtflags) as i32)) {
            8
        } else {
            if ((basefield as i32) == ((8 as std__Ios_Fmtflags) as i32)) {
                16
            } else {
                if ((basefield as i32) == (((0) as std__Ios_Fmtflags) as i32)) {
                    0
                } else {
                    10
                }
            }
        };
        let mut negative: bool = false;
        if ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            let mut c: i8 = ({
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            });
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (((*grouping.borrow()).len() <= 1) || ((c as i32) != (separator as i32)))
            {
                negative = ((c as i32) == ((('-' as i8) as i8) as i32));
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_87(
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
        {
            any = true;
            group = 1;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_87(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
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
                group = 0;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if (base == 0) {
                base = 8;
            }
        }
        if (base == 0) {
            base = 10;
        }
        let mut is_signed: bool = false;
        let mut max: u64 = ((<u64>::MAX) as u64);
        let mut limit: u64 = if (is_signed) && (negative) {
            (max).wrapping_add(1_u64)
        } else {
            max
        };
        let mut number: u64 = 0_u64;
        let mut overflow: bool = false;
        let mut valid: bool = true;
        object!(groups, (CxxVector<i32>), |groups| CxxVector::construct(
            (groups.clone()),
            ()
        ));
        'loop_: while ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            'for_body: {
                let mut c: i8 = ({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                });
                if (!((*grouping.borrow()).len() <= 1)) && ((c as i32) == (separator as i32)) {
                    if (group == 0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    group = 0;
                    break 'for_body;
                }
                let mut digit: i32 = ({
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                });
                if (digit >= base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number > ((limit).wrapping_sub((digit as u64))).wrapping_div((base as u64))) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul((base as u64))).wrapping_add((digit as u64));
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
            if !({
                __cpp2rust_check_groups_110(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write((4 as std__Ios_Iostate));
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_u64);
            state.write((4 as std__Ios_Iostate));
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <u64>::MIN
            } else {
                <u64>::MAX
            };
            value.write(__rhs);
            state.write((4 as std__Ios_Iostate));
        } else {
            value.write(if negative {
                (0_u64).wrapping_sub(number)
            } else {
                number
            });
        }
        if ({
            operator_eq_86(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            operator_bitor_assign_44(LvalueRef::bind((state).clone()), (2 as std__Ios_Iostate));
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
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, (Vec<i8>), |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut separator: i8 =
            ({ std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) });
        let mut basefield: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({ std_ios_base::flags_4(LvalueRef::bind((stream).clone())) }),
                (74 as std__Ios_Fmtflags),
            )
        });
        let mut base: i32 = if ((basefield as i32) == ((64 as std__Ios_Fmtflags) as i32)) {
            8
        } else {
            if ((basefield as i32) == ((8 as std__Ios_Fmtflags) as i32)) {
                16
            } else {
                if ((basefield as i32) == (((0) as std__Ios_Fmtflags) as i32)) {
                    0
                } else {
                    10
                }
            }
        };
        let mut negative: bool = false;
        if ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            let mut c: i8 = ({
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(in_.as_pointer()),
                )
            });
            if (((c as i32) == ((('-' as i8) as i8) as i32))
                || ((c as i32) == ((('+' as i8) as i8) as i32)))
                && (((*grouping.borrow()).len() <= 1) || ((c as i32) != (separator as i32)))
            {
                negative = ((c as i32) == ((('-' as i8) as i8) as i32));
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            }
        }
        let mut any: bool = false;
        let mut group: i32 = 0;
        if ({
            operator_ne_87(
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
        {
            any = true;
            group = 1;
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
            if ({
                operator_ne_87(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(end.as_pointer()),
                )
            }) && (base != 8)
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
                group = 0;
                base = 16;
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(in_.as_pointer()),
                );
            } else if (base == 0) {
                base = 8;
            }
        }
        if (base == 0) {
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
        object!(groups, (CxxVector<i32>), |groups| CxxVector::construct(
            (groups.clone()),
            ()
        ));
        'loop_: while ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            'for_body: {
                let mut c: i8 = ({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                });
                if (!((*grouping.borrow()).len() <= 1)) && ((c as i32) == (separator as i32)) {
                    if (group == 0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    group = 0;
                    break 'for_body;
                }
                let mut digit: i32 = ({
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                });
                if (digit >= base) {
                    break 'loop_;
                }
                any = true;
                group.prefix_inc();
                if (number > ((limit).wrapping_sub((digit as u64))).wrapping_div((base as u64))) {
                    overflow = true;
                } else {
                    number = ((number).wrapping_mul((base as u64))).wrapping_add((digit as u64));
                }
            }
            std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
                in_.as_pointer(),
            ));
        }
        if !((*groups.borrow()).empty()) {
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
            if !({
                __cpp2rust_check_groups_110(
                    LvalueRef::bind(groups.as_pointer()),
                    LvalueRef::bind(grouping.as_pointer()),
                )
            }) {
                state.write((4 as std__Ios_Iostate));
            }
        }
        if (!(any)) || (!(valid)) {
            value.write(0_u64);
            state.write((4 as std__Ios_Iostate));
        } else if overflow {
            let __rhs = if (is_signed) && (negative) {
                <u64>::MIN
            } else {
                <u64>::MAX
            };
            value.write(__rhs);
            state.write((4 as std__Ios_Iostate));
        } else {
            value.write(
                (if negative {
                    (0_u64).wrapping_sub(number)
                } else {
                    number
                } as u64),
            );
        }
        if ({
            operator_eq_86(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            operator_bitor_assign_44(LvalueRef::bind((state).clone()), (2 as std__Ios_Iostate));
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
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, (Vec<i8>), |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut separator: i8 =
            ({ std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) });
        let mut point: i8 =
            ({ std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) });
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        object!(groups, (CxxVector<i32>), |groups| CxxVector::construct(
            (groups.clone()),
            ()
        ));
        let mut group: i32 = 0;
        let mut has_digits: bool = false;
        let mut has_point: bool = false;
        let mut has_exponent: bool = false;
        let mut valid: bool = true;
        'loop_: while ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            'for_body: {
                let mut c: i8 = ({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                });
                let mut digit: i32 = ({
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                });
                if (digit < 10) {
                    {
                        (*text.borrow_mut())
                            .append_chars(&[(((('0' as i8) as i32) + digit) as i8)]);
                    };
                    has_digits = true;
                    group.prefix_inc();
                } else if ((c as i32) == (point as i32)) && (!(has_point)) && (!(has_exponent)) {
                    if !((*groups.borrow()).empty()) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    }
                    {
                        (*text.borrow_mut()).append_chars(&[('.' as i8)]);
                    };
                    has_point = true;
                } else if (!((*grouping.borrow()).len() <= 1))
                    && ((c as i32) == (separator as i32))
                    && (!(has_point))
                    && (!(has_exponent))
                {
                    if (group == 0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    group = 0;
                } else if (digit == 14) && (has_digits) && (!(has_exponent)) {
                    if (!((*groups.borrow()).empty())) && (!(has_point)) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    }
                    {
                        (*text.borrow_mut()).append_chars(&[('e' as i8)]);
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
                        let mut __tmp_84 = {
                            if ((c as i32) == ((('-' as i8) as i8) as i32)) {
                                ('-' as i8)
                            } else {
                                ('+' as i8)
                            }
                        };
                        (*text.borrow_mut()).append_chars(&[(__tmp_84)]);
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
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
        }
        value.write(0_f32);
        if (valid) && (has_digits) {
            object!(guard, (std___cpp2rust_c_locale), |guard| {
                temporary!(__tmp_85: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std___cpp2rust_c_locale::constructor_1(
                    guard.clone(),
                    1,
                    LvalueRef::bind(temporary!(
                        __tmp_85 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            });
            let rest: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
            ({
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__parse_27(
                    (text.decay()),
                    (rest.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            });
            if ((((*rest.borrow()).read()) as i32) != (('\0' as i8) as i32)) {
                value.write(0_f32);
                state.write((4 as std__Ios_Iostate));
            } else if ({ (value.read()) } > { <f32>::MAX }) {
                let __rhs = <f32>::MAX;
                value.write(__rhs);
                state.write((4 as std__Ios_Iostate));
            } else if ({ (value.read()) } < { (-3.4028235e+38_f32 as f32) }) {
                let __rhs = (-3.4028235e+38_f32 as f32);
                value.write(__rhs);
                state.write((4 as std__Ios_Iostate));
            }
            if (!((*groups.borrow()).empty()))
                && (!({
                    __cpp2rust_check_groups_110(
                        LvalueRef::bind(groups.as_pointer()),
                        LvalueRef::bind(grouping.as_pointer()),
                    )
                }))
            {
                state.write((4 as std__Ios_Iostate));
            }
        } else {
            state.write((4 as std__Ios_Iostate));
        }
        if ({
            operator_eq_86(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            operator_bitor_assign_44(LvalueRef::bind((state).clone()), (2 as std__Ios_Iostate));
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
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, (Vec<i8>), |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut separator: i8 =
            ({ std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) });
        let mut point: i8 =
            ({ std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) });
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        object!(groups, (CxxVector<i32>), |groups| CxxVector::construct(
            (groups.clone()),
            ()
        ));
        let mut group: i32 = 0;
        let mut has_digits: bool = false;
        let mut has_point: bool = false;
        let mut has_exponent: bool = false;
        let mut valid: bool = true;
        'loop_: while ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            'for_body: {
                let mut c: i8 = ({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                });
                let mut digit: i32 = ({
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                });
                if (digit < 10) {
                    {
                        (*text.borrow_mut())
                            .append_chars(&[(((('0' as i8) as i32) + digit) as i8)]);
                    };
                    has_digits = true;
                    group.prefix_inc();
                } else if ((c as i32) == (point as i32)) && (!(has_point)) && (!(has_exponent)) {
                    if !((*groups.borrow()).empty()) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    }
                    {
                        (*text.borrow_mut()).append_chars(&[('.' as i8)]);
                    };
                    has_point = true;
                } else if (!((*grouping.borrow()).len() <= 1))
                    && ((c as i32) == (separator as i32))
                    && (!(has_point))
                    && (!(has_exponent))
                {
                    if (group == 0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    group = 0;
                } else if (digit == 14) && (has_digits) && (!(has_exponent)) {
                    if (!((*groups.borrow()).empty())) && (!(has_point)) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    }
                    {
                        (*text.borrow_mut()).append_chars(&[('e' as i8)]);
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
                        let mut __tmp_86 = {
                            if ((c as i32) == ((('-' as i8) as i8) as i32)) {
                                ('-' as i8)
                            } else {
                                ('+' as i8)
                            }
                        };
                        (*text.borrow_mut()).append_chars(&[(__tmp_86)]);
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
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
        }
        value.write(0_f64);
        if (valid) && (has_digits) {
            object!(guard, (std___cpp2rust_c_locale), |guard| {
                temporary!(__tmp_87: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std___cpp2rust_c_locale::constructor_1(
                    guard.clone(),
                    1,
                    LvalueRef::bind(temporary!(
                        __tmp_87 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            });
            let rest: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
            ({
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__parse_28(
                    (text.decay()),
                    (rest.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            });
            if ((((*rest.borrow()).read()) as i32) != (('\0' as i8) as i32)) {
                value.write(0_f64);
                state.write((4 as std__Ios_Iostate));
            } else if ({ (value.read()) } > { <f64>::MAX }) {
                let __rhs = <f64>::MAX;
                value.write(__rhs);
                state.write((4 as std__Ios_Iostate));
            } else if ({ (value.read()) } < { (-1.7976931348623157e+308_f64 as f64) }) {
                let __rhs = (-1.7976931348623157e+308_f64 as f64);
                value.write(__rhs);
                state.write((4 as std__Ios_Iostate));
            }
            if (!((*groups.borrow()).empty()))
                && (!({
                    __cpp2rust_check_groups_110(
                        LvalueRef::bind(groups.as_pointer()),
                        LvalueRef::bind(grouping.as_pointer()),
                    )
                }))
            {
                state.write((4 as std__Ios_Iostate));
            }
        } else {
            state.write((4 as std__Ios_Iostate));
        }
        if ({
            operator_eq_86(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            operator_bitor_assign_44(LvalueRef::bind((state).clone()), (2 as std__Ios_Iostate));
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
            use_facet_28(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        object!(grouping, (Vec<i8>), |grouping| ({
            std_numpunct_char_::grouping(LvalueRef::bind((marks).clone()), grouping.clone())
        }));
        let mut separator: i8 =
            ({ std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) });
        let mut point: i8 =
            ({ std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) });
        let text: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_text = DestroyGuard::new(&text);
        object!(groups, (CxxVector<i32>), |groups| CxxVector::construct(
            (groups.clone()),
            ()
        ));
        let mut group: i32 = 0;
        let mut has_digits: bool = false;
        let mut has_point: bool = false;
        let mut has_exponent: bool = false;
        let mut valid: bool = true;
        'loop_: while ({
            operator_ne_87(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            'for_body: {
                let mut c: i8 = ({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(in_.as_pointer()),
                    )
                });
                let mut digit: i32 = ({
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__digit(
                        c,
                    )
                });
                if (digit < 10) {
                    {
                        (*text.borrow_mut())
                            .append_chars(&[(((('0' as i8) as i32) + digit) as i8)]);
                    };
                    has_digits = true;
                    group.prefix_inc();
                } else if ((c as i32) == (point as i32)) && (!(has_point)) && (!(has_exponent)) {
                    if !((*groups.borrow()).empty()) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    }
                    {
                        (*text.borrow_mut()).append_chars(&[('.' as i8)]);
                    };
                    has_point = true;
                } else if (!((*grouping.borrow()).len() <= 1))
                    && ((c as i32) == (separator as i32))
                    && (!(has_point))
                    && (!(has_exponent))
                {
                    if (group == 0) {
                        valid = false;
                        break 'loop_;
                    }
                    CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    group = 0;
                } else if (digit == 14) && (has_digits) && (!(has_exponent)) {
                    if (!((*groups.borrow()).empty())) && (!(has_point)) {
                        CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
                    }
                    {
                        (*text.borrow_mut()).append_chars(&[('e' as i8)]);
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
                        let mut __tmp_88 = {
                            if ((c as i32) == ((('-' as i8) as i8) as i32)) {
                                ('-' as i8)
                            } else {
                                ('+' as i8)
                            }
                        };
                        (*text.borrow_mut()).append_chars(&[(__tmp_88)]);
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
            CxxVector::push_back((groups.as_pointer()).bind_lvalue(), (group));
        }
        value.write(0_f64);
        if (valid) && (has_digits) {
            object!(guard, (std___cpp2rust_c_locale), |guard| {
                temporary!(__tmp_89: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std___cpp2rust_c_locale::constructor_1(
                    guard.clone(),
                    1,
                    LvalueRef::bind(temporary!(
                        __tmp_89 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            });
            let rest: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
            ({
                std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::__parse_29(
                    (text.decay()),
                    (rest.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            });
            if ((((*rest.borrow()).read()) as i32) != (('\0' as i8) as i32)) {
                value.write(0_f64);
                state.write((4 as std__Ios_Iostate));
            } else if ({ (value.read()) } > { <f64>::MAX }) {
                let __rhs = <f64>::MAX;
                value.write(__rhs);
                state.write((4 as std__Ios_Iostate));
            } else if ({ (value.read()) } < { (f64::NEG_INFINITY as f64) }) {
                let __rhs = (f64::NEG_INFINITY as f64);
                value.write(__rhs);
                state.write((4 as std__Ios_Iostate));
            }
            if (!((*groups.borrow()).empty()))
                && (!({
                    __cpp2rust_check_groups_110(
                        LvalueRef::bind(groups.as_pointer()),
                        LvalueRef::bind(grouping.as_pointer()),
                    )
                }))
            {
                state.write((4 as std__Ios_Iostate));
            }
        } else {
            state.write((4 as std__Ios_Iostate));
        }
        if ({
            operator_eq_86(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(end.as_pointer()),
            )
        }) {
            operator_bitor_assign_44(LvalueRef::bind((state).clone()), (2 as std__Ios_Iostate));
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
libcc2rs::shared_static!(
    static table_101: Value<std___cpp2rust_ctype_table> = Rc::new(RefCell::new({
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
            if __type == ::std::any::TypeId::of::<std_ios_base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_ios_base> for std_basic_ios_char__std_char_traits_char__ {
    fn upcast(__p: Ptr<std_basic_ios_char__std_char_traits_char__>) -> Ptr<std_ios_base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_basic_ios_char__std_char_traits_char__> for std_ios_base {
    fn downcast(__p: Ptr<std_ios_base>) -> Ptr<std_basic_ios_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_basic_ios_char__std_char_traits_char__>(offset_of_field!(
                std_basic_ios_char__std_char_traits_char__,
                __base
            ))
        })
    }
}
impl Polymorphic for std_basic_ios_char__std_char_traits_char__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std_basic_ios_char__std_char_traits_char__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
    pub fn operator_not(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({
            std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind(this.clone()))
        });
    }
    pub fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        let __rhs = if !((this.with(|__s| __s.buffer_.clone())).is_null()) {
            state
        } else {
            ({ operator_bitor_43(state, (1 as std__Ios_Iostate)) })
        };
        field!(field!(this, __base), state_).write(__rhs);
        if ((({
            operator_bitand_42(
                this.with(|__s| __s.__base.exceptions_),
                this.with(|__s| __s.__base.state_),
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32))
        {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_ios_base_failure as ZeroInitialization>::zero_init());
                    {
                        temporary!(__tmp_90: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        std_ios_base_failure::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"basic_ios::clear"),
                            LvalueRef::bind(temporary!(
                                __tmp_90 = Rc::new(RefCell::new(
                                    ({ make_error_code_47(std_io_errc_stream,) })
                                ))
                            )),
                        )
                    };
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
                            (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
                        )
                    }),
                    ("St9exception", |__p| {
                        Box::new((__p).map_non_null(|__p| {
                            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
                        }))
                    }),
                ],
            );
        }
    }
    pub fn setstate(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        ({
            std_basic_ios_char__std_char_traits_char__::clear(
                LvalueRef::bind(this.clone()),
                ({ operator_bitor_43(this.with(|__s| __s.__base.state_), state) }),
            )
        });
    }
    pub fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((this.with(|__s| __s.__base.state_) as i32) == ((0 as std__Ios_Iostate) as i32));
    }
    pub fn eof(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((({
            operator_bitand_42(this.with(|__s| __s.__base.state_), (2 as std__Ios_Iostate))
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32));
    }
    pub fn fail(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((({
            operator_bitand_42(
                this.with(|__s| __s.__base.state_),
                ({ operator_bitor_43((1 as std__Ios_Iostate), (4 as std__Ios_Iostate)) }),
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32));
    }
    pub fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((({
            operator_bitand_42(this.with(|__s| __s.__base.state_), (1 as std__Ios_Iostate))
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32));
    }
    pub fn tie_14(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.const_cast();
        return this.with(|__s| __s.tie_.clone());
    }
    pub fn tie_15(
        this: LvalueRef<Self>,
        mut stream: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let mut old: Ptr<std_basic_ostream_char__std_char_traits_char__> =
            this.with(|__s| __s.tie_.clone());
        field!(this, tie_).write((stream).clone());
        return old;
    }
    pub fn rdbuf_16(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.const_cast();
        return this.with(|__s| __s.buffer_.clone());
    }
    pub fn rdbuf_17(
        this: LvalueRef<Self>,
        mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        let mut old: Ptr<std_basic_streambuf_char__std_char_traits_char__> =
            this.with(|__s| __s.buffer_.clone());
        field!(this, buffer_).write((buffer).clone());
        ({
            std_basic_ios_char__std_char_traits_char__::clear(
                LvalueRef::bind(this.clone()),
                (0 as std__Ios_Iostate),
            )
        });
        return old;
    }
    pub fn fill_19(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return if this.with(|__s| __s.has_fill_) {
            this.with(|__s| __s.fill_)
        } else {
            ({
                std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(this.clone()),
                    (' ' as i8),
                )
            })
        };
    }
    pub fn widen(this: LvalueRef<Const<Self>>, mut c: i8) -> i8 {
        let this = this.const_cast();
        return ({
            std_ctype_char_::widen_10(
                LvalueRef::bind(
                    ({
                        use_facet_26(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            locale_
                        )))
                    })
                    .const_cast(),
                ),
                c,
            )
        });
    }
    pub fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        operator_bitor_assign_44(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            (1 as std__Ios_Iostate),
        );
        if ((({
            operator_bitand_42(
                this.with(|__s| __s.__base.exceptions_),
                (1 as std__Ios_Iostate),
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32))
        {
            ::libcc2rs::rethrow();
        }
    }
    pub fn __set_state(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        operator_bitor_assign_44(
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
        let __rhs = ({ operator_bitor_36((4096 as std__Ios_Fmtflags), (2 as std__Ios_Fmtflags)) });
        field!(field!(this, __base), flags_).write(__rhs);
        field!(field!(this, __base), precision_).write(6_isize);
        field!(field!(this, __base), width_).write(0_isize);
        field!(field!(this, __base), exceptions_).write((0 as std__Ios_Iostate));
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__std_char_traits_char__>::null());
        field!(this, has_fill_).write(false);
        field!(this, buffer_).write((buffer).clone());
        field!(field!(this, __base), state_).write(if !((buffer).is_null()) {
            goodbit_69.with(|rc| *rc.borrow())
        } else {
            badbit_66.with(|rc| *rc.borrow())
        });
    }
    fn swap(this: LvalueRef<Self>, other: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_ios_base::__swap_format(
                LvalueRef::bind(field_ptr!(this, __base)),
                LvalueRef::bind(field_ptr!(other, __base)),
            )
        });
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
                stream.with(|__s| __s.__vbase_ptr.clone()),
            ))
        })
        .is_null()))
            && ({
                std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                    stream.with(|__s| __s.__vbase_ptr.clone()),
                ))
            })
        {
            ({
                std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                    ({
                        std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                            stream.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    }),
                ))
            });
        }
        if ({
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                stream.with(|__s| __s.__vbase_ptr.clone()),
            ))
        }) {
            field!(this, ok_).write(true);
        } else if ({
            std_basic_ios_char__std_char_traits_char__::bad(LvalueRef::bind(
                stream.with(|__s| __s.__vbase_ptr.clone()),
            ))
        }) {
            ({
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(stream.with(|__s| __s.__vbase_ptr.clone())),
                    (4 as std__Ios_Iostate),
                )
            });
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return this.with(|__s| __s.ok_);
    }
}
impl Destructible for std_basic_ostream_char__sentry {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((({
            operator_bitand_35(
                ({
                    std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                        this.with(|__s| __s.stream_.clone())
                            .with(|__s| __s.__vbase_ptr.clone()),
                        __base
                    )))
                }),
                (8192 as std__Ios_Fmtflags),
            )
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32))
            && (!(libcc2rs::uncaught_exceptions() > 0))
            && ({
                std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                    this.with(|__s| __s.stream_.clone())
                        .with(|__s| __s.__vbase_ptr.clone()),
                ))
            })
            && (!(({
                std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    this.with(|__s| __s.stream_.clone())
                        .with(|__s| __s.__vbase_ptr.clone()),
                ))
            })
            .is_null()))
            && (({
                std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                    ({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            this.with(|__s| __s.stream_.clone())
                                .with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    }),
                ))
            }) == -1_i32)
        {
            ({
                std_basic_ios_char__std_char_traits_char__::__set_state(
                    LvalueRef::bind(
                        this.with(|__s| __s.stream_.clone())
                            .with(|__s| __s.__vbase_ptr.clone()),
                    ),
                    (1 as std__Ios_Iostate),
                )
            });
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(96)]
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
            if __type == ::std::any::TypeId::of::<std_ios_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| {
                            field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base)
                        })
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
impl Upcast<std_basic_ios_char__std_char_traits_char__>
    for std_basic_ostream_char__std_char_traits_char__
{
    fn upcast(
        __p: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_ios_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<std_ios_base> for std_basic_ostream_char__std_char_traits_char__ {
    fn upcast(__p: Ptr<std_basic_ostream_char__std_char_traits_char__>) -> Ptr<std_ios_base> {
        (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base))
    }
}
impl Polymorphic for std_basic_ostream_char__std_char_traits_char__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        ({
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                (buffer).clone(),
            )
        });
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
    pub fn operator_shl_9(
        this: LvalueRef<Self>,
        mut value: i32,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            if ({
                std_basic_ostream_char__std_char_traits_char__::__is_decimal(LvalueRef::bind(
                    this.clone(),
                ))
            }) {
                (({
                    std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                        LvalueRef::bind(this.clone()),
                        (value as i64),
                    )
                })
                .as_pointer())
            } else {
                (({
                    std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                        LvalueRef::bind(this.clone()),
                        ((value as u32) as i64),
                    )
                })
                .as_pointer())
            },
        );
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
        if ({ std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) }) {
            let mut state: std__Ios_Iostate = (0 as std__Ios_Iostate);
            match ::libcc2rs::catch::<()>(&["..."], || {
                if {
                    temporary!(__tmp_91: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_92: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_91 = Rc::new(RefCell::new(
                                ({
                                    std_basic_streambuf_char__std_char_traits_char__::sputc(
                                        LvalueRef::bind(
                                            ({
                                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                                    LvalueRef::bind(
                                                        this.with(|__s| __s.__vbase_ptr.clone()),
                                                    ),
                                                )
                                            }),
                                        ),
                                        c,
                                    )
                                })
                            ))
                        );
                        temporary!(__tmp_92 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                        char_traits_eq_int_type_82(
                            LvalueRef::bind(__tmp_91.as_pointer()),
                            LvalueRef::bind(__tmp_92.as_pointer()),
                        )
                    })
                } {
                    state = (1 as std__Ios_Iostate);
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    ({
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    });
                }
                _ => unreachable!(),
            };
            if ((state as i32) != ((0 as std__Ios_Iostate) as i32)) {
                ({
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                        state,
                    )
                });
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
                this.with(|__s| __s.__vbase_ptr.clone()),
            ))
        })
        .is_null())
        {
            object!(
                ok,
                std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind((this).clone()))
            );
            if ({ std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) }) {
                let mut state: std__Ios_Iostate = (0 as std__Ios_Iostate);
                match ::libcc2rs::catch::<()>(&["..."], || {
                    if (({
                        std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                            ({
                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                                )
                            }),
                        ))
                    }) == -1_i32)
                    {
                        state = (1 as std__Ios_Iostate);
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        ({
                            std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                                this.with(|__s| __s.__vbase_ptr.clone()),
                            ))
                        });
                    }
                    _ => unreachable!(),
                };
                if ((state as i32) != ((0 as std__Ios_Iostate) as i32)) {
                    ({
                        std_basic_ios_char__std_char_traits_char__::setstate(
                            LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                            state,
                        )
                    });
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
        if ({ std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) }) {
            let mut good: bool = true;
            match ::libcc2rs::catch::<()>(&["..."], || {
                let mut padding: isize = if (({
                    std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                        this.with(|__s| __s.__vbase_ptr.clone()),
                        __base
                    )))
                }) > n)
                {
                    (({
                        std_ios_base::width_11(LvalueRef::bind(field_ptr!(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                            __base
                        )))
                    }) - n)
                } else {
                    0_isize
                };
                let mut left: bool = ((({
                    operator_bitand_35(
                        ({
                            std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                this.with(|__s| __s.__vbase_ptr.clone()),
                                __base
                            )))
                        }),
                        (176 as std__Ios_Fmtflags),
                    )
                }) as i32)
                    == ((32 as std__Ios_Fmtflags) as i32));
                good = ((left)
                    || ({
                        std_basic_ostream_char__std_char_traits_char__::__pad(
                            LvalueRef::bind(this.clone()),
                            padding,
                        )
                    }))
                    && ({
                        ({
                            std_basic_streambuf_char__std_char_traits_char__::sputn(
                                LvalueRef::bind(
                                    ({
                                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                            LvalueRef::bind(
                                                this.with(|__s| __s.__vbase_ptr.clone()),
                                            ),
                                        )
                                    }),
                                ),
                                (chars).clone(),
                                n,
                            )
                        })
                    } == { n })
                    && ((!(left))
                        || ({
                            std_basic_ostream_char__std_char_traits_char__::__pad(
                                LvalueRef::bind(this.clone()),
                                padding,
                            )
                        }));
                ({
                    std_ios_base::width_12(
                        LvalueRef::bind(field_ptr!(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                            __base
                        )),
                        0_isize,
                    )
                });
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    ({
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    });
                }
                _ => unreachable!(),
            };
            if !(good) {
                ({
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                        (1 as std__Ios_Iostate),
                    )
                });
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
        ({
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null(),
            )
        });
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_basic_ios_char__std_char_traits_char__::swap(
                LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                LvalueRef::bind(other.with(|__s| __s.__vbase_ptr.clone())),
            )
        });
    }
    fn __is_decimal(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        let mut base: std__Ios_Fmtflags = ({
            operator_bitand_35(
                ({
                    std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                        this.with(|__s| __s.__vbase_ptr.clone()),
                        __base
                    )))
                }),
                (74 as std__Ios_Fmtflags),
            )
        });
        return ((base as i32) != ((64 as std__Ios_Fmtflags) as i32))
            && ((base as i32) != ((8 as std__Ios_Fmtflags) as i32));
    }
    fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_pointer();
        let mut fill: i8 = ({
            std_basic_ios_char__std_char_traits_char__::fill_19(LvalueRef::bind(
                this.with(|__s| __s.__vbase_ptr.clone()),
            ))
        });
        'loop_: while (n > 0_isize) {
            'for_body: {
                if {
                    temporary!(__tmp_93: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_94: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_93 = Rc::new(RefCell::new(
                                ({
                                    std_basic_streambuf_char__std_char_traits_char__::sputc(
                                        LvalueRef::bind(
                                            ({
                                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                                    LvalueRef::bind(
                                                        this.with(|__s| __s.__vbase_ptr.clone()),
                                                    ),
                                                )
                                            }),
                                        ),
                                        fill,
                                    )
                                })
                            ))
                        );
                        temporary!(__tmp_94 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                        char_traits_eq_int_type_82(
                            LvalueRef::bind(__tmp_93.as_pointer()),
                            LvalueRef::bind(__tmp_94.as_pointer()),
                        )
                    })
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
        if ({ std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) }) {
            let mut state: std__Ios_Iostate = (0 as std__Ios_Iostate);
            match ::libcc2rs::catch::<()>(&["..."], || {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        LvalueRef::bind((this).clone())
                    )
                );
                if {
                    temporary!(__tmp_95: Value<std_ostreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        std_ostreambuf_iterator_char__std_char_traits_char__::failed(
                            LvalueRef::bind(temporary!(
                                __tmp_95 = Rc::new(RefCell::new(
                                    ({
                                        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_3 ( LvalueRef::bind((( { use_facet_27 ( LvalueRef ::bind ( (( { std_ios_base::_M_getloc ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . __vbase_ptr .clone()) , __base) ) , ) } ) ).const_cast() ) , ) } ) ).const_cast() ) , { ((*out.borrow()) ).clone()  } , LvalueRef ::bind ( field_ptr!(this .with(|__s| __s . __vbase_ptr .clone()) , __base) ) , ( { std_basic_ios_char__std_char_traits_char__::fill_19 ( LvalueRef::bind(this .with(|__s| __s . __vbase_ptr .clone()) ) , ) } ) , value , )
                                    })
                                ))
                            )),
                        )
                    })
                } {
                    state = (1 as std__Ios_Iostate);
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    ({
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    });
                }
                _ => unreachable!(),
            };
            if ((state as i32) != ((0 as std__Ios_Iostate) as i32)) {
                ({
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                        state,
                    )
                });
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
        ({
            std_basic_ostream_char__std_char_traits_char__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_shl_113(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    c: i8,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let c: Value<i8> = Rc::new(RefCell::new(c));
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind((out).clone()),
                (c.as_pointer()),
                1_isize,
            )
        })
        .as_pointer(),
    );
}
pub fn operator_shl_114(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut text: Ptr<i8>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    if (text).is_null() {
        ({
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(out.with(|__s| __s.__vbase_ptr.clone())),
                (1 as std__Ios_Iostate),
            )
        });
        return LvalueRef::bind((out).clone());
    }
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind((out).clone()),
                (text).clone(),
                (({ char_traits_length_115((text).clone()) }) as isize),
            )
        })
        .as_pointer(),
    );
}
pub fn operator_shl_116(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    text: LvalueRef<Const<Vec<i8>>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let text = text.const_cast();
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind((out).clone()),
                (text.decay()),
                { (((*text.upgrade().deref()).len() - 1) as isize) },
            )
        })
        .as_pointer(),
    );
}
pub fn endl_117(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    return LvalueRef::bind(
        ({
            std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                ({
                    std_basic_ostream_char__std_char_traits_char__::put(
                        LvalueRef::bind((out).clone()),
                        ({
                            std_basic_ios_char__std_char_traits_char__::widen(
                                LvalueRef::bind(out.with(|__s| __s.__vbase_ptr.clone())),
                                ('\n' as i8),
                            )
                        }),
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
        let mut state: std__Ios_Iostate = (0 as std__Ios_Iostate);
        if ({
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                stream.with(|__s| __s.__vbase_ptr.clone()),
            ))
        }) {
            match ::libcc2rs::catch::<()>(&["..."], || {
                if !(({
                    std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                        stream.with(|__s| __s.__vbase_ptr.clone()),
                    ))
                })
                .is_null())
                {
                    ({
                        std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                            ({
                                std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                                    stream.with(|__s| __s.__vbase_ptr.clone()),
                                ))
                            }),
                        ))
                    });
                }
                if (!(keep_spaces))
                    && ((({
                        operator_bitand_35(
                            ({
                                std_ios_base::flags_4(LvalueRef::bind(field_ptr!(
                                    stream.with(|__s| __s.__vbase_ptr.clone()),
                                    __base
                                )))
                            }),
                            (4096 as std__Ios_Fmtflags),
                        )
                    }) as i32)
                        != (((0) as std__Ios_Fmtflags) as i32))
                {
                    state = ({
                        std_basic_istream_char__std_char_traits_char__::__skip_spaces(
                            LvalueRef::bind((stream).clone()),
                        )
                    });
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    ({
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            stream.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    });
                }
                _ => unreachable!(),
            };
        }
        if ({
            std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                stream.with(|__s| __s.__vbase_ptr.clone()),
            ))
        }) && ((state as i32) == ((0 as std__Ios_Iostate) as i32))
        {
            field!(this, ok_).write(true);
        } else {
            ({
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(stream.with(|__s| __s.__vbase_ptr.clone())),
                    ({ operator_bitor_43(state, (4 as std__Ios_Iostate)) }),
                )
            });
        }
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return this.with(|__s| __s.ok_);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(104)]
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
            if __type == ::std::any::TypeId::of::<std_ios_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| {
                            field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base)
                        })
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
impl Upcast<std_basic_ios_char__std_char_traits_char__>
    for std_basic_istream_char__std_char_traits_char__
{
    fn upcast(
        __p: Ptr<std_basic_istream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_ios_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<std_ios_base> for std_basic_istream_char__std_char_traits_char__ {
    fn upcast(__p: Ptr<std_basic_istream_char__std_char_traits_char__>) -> Ptr<std_ios_base> {
        (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base))
    }
}
impl Polymorphic for std_basic_istream_char__std_char_traits_char__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std_basic_istream_char__std_char_traits_char__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        ({
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                (buffer).clone(),
            )
        });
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
    pub fn __is_end(c: i32) -> bool {
        let c: Value<i32> = Rc::new(RefCell::new(c));
        return {
            temporary!(__tmp_96: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_96 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                char_traits_eq_int_type_82(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_96.as_pointer()),
                )
            })
        };
    }
    pub fn __skip_spaces(this: LvalueRef<Self>) -> std__Ios_Iostate {
        let this = this.as_pointer();
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_26(LvalueRef::bind(
                ({
                    std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                        this.with(|__s| __s.__vbase_ptr.clone()),
                        __base
                    )))
                })
                .const_cast(),
            ))
        })
        .const_cast();
        let c: Value<i32> = Rc::new(RefCell::new(
            ({
                std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                    ({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    }),
                ))
            }),
        ));
        'loop_: while (!({
            std_basic_istream_char__std_char_traits_char__::__is_end({ (*c.borrow()) })
        })) && ({
            std_ctype_char_::is_2(
                LvalueRef::bind((kinds).clone()),
                (8192 as u16),
                ({ char_traits_to_char_type_85(LvalueRef::bind(c.as_pointer())) }),
            )
        }) {
            let __rhs = ({
                std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind(
                    ({
                        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    }),
                ))
            });
            (*c.borrow_mut()) = __rhs;
        }
        return if ({ std_basic_istream_char__std_char_traits_char__::__is_end({ (*c.borrow()) }) })
        {
            eofbit_67.with(|rc| *rc.borrow())
        } else {
            goodbit_69.with(|rc| *rc.borrow())
        };
    }
    fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_basic_ios_char__std_char_traits_char__::swap(
                LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                LvalueRef::bind(other.with(|__s| __s.__vbase_ptr.clone())),
            )
        });
        swap(
            ((field_ptr!(this, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
            ((field_ptr!(other, count_)).reinterpret_cast::<i64>()).bind_lvalue(),
        );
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
        let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new((0 as std__Ios_Iostate)));
        let mut read: isize = 0_isize;
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), false)
        );
        if ({ std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) }) {
            match ::libcc2rs::catch::<()>(&["..."], || {
                ({ (*start.borrow()).call() });
                let kinds: Ptr<std_ctype_char_> = ({
                    use_facet_26(LvalueRef::bind(
                        ({
                            std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                                this.with(|__s| __s.__vbase_ptr.clone()),
                                __base
                            )))
                        })
                        .const_cast(),
                    ))
                })
                .const_cast();
                let c: Value<i32> = Rc::new(RefCell::new(
                    ({
                        std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                            ({
                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                                )
                            }),
                        ))
                    }),
                ));
                'loop_: while (read < n)
                    && (!({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ (*c.borrow()) })
                    }))
                    && (!({
                        std_ctype_char_::is_2(
                            LvalueRef::bind((kinds).clone()),
                            (8192 as u16),
                            ({ char_traits_to_char_type_85(LvalueRef::bind(c.as_pointer())) }),
                        )
                    }))
                {
                    ({
                        (*put.borrow()).call(
                            ({ char_traits_to_char_type_85(LvalueRef::bind(c.as_pointer())) }),
                        )
                    });
                    read.prefix_inc();
                    let __rhs = ({
                        std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind(
                            ({
                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                                )
                            }),
                        ))
                    });
                    (*c.borrow_mut()) = __rhs;
                }
                if (read < n)
                    && ({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ (*c.borrow()) })
                    })
                {
                    (*state.borrow_mut()) = (2 as std__Ios_Iostate);
                }
                ({
                    std_ios_base::width_12(
                        LvalueRef::bind(field_ptr!(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                            __base
                        )),
                        0_isize,
                    )
                });
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    ({
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    });
                }
                _ => unreachable!(),
            };
            if (read == 0_isize) {
                operator_bitor_assign_44(
                    LvalueRef::bind(state.as_pointer()),
                    (4 as std__Ios_Iostate),
                );
            }
            if (((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32)) {
                ({
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                        { (*state.borrow()) },
                    )
                });
            }
        }
        return if ({ std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) }) {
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
        let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new((0 as std__Ios_Iostate)));
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((this).clone()), true)
        );
        if ({ std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) }) {
            let mut extracted: bool = false;
            match ::libcc2rs::catch::<()>(&["..."], || {
                text.with_mut(|__b0| {
                    (*__b0).clear();
                    (*__b0).push(0)
                });
                let c: Value<i32> = Rc::new(RefCell::new(
                    ({
                        std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                            ({
                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                                )
                            }),
                        ))
                    }),
                ));
                'loop_: while {
                    temporary!(__tmp_97: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    (!({
                        std_basic_istream_char__std_char_traits_char__::__is_end({ (*c.borrow()) })
                    })) && (!({
                        temporary!(
                            __tmp_97 = Rc::new(RefCell::new(
                                ({ char_traits_to_char_type_85(LvalueRef::bind(c.as_pointer()),) })
                            ))
                        );
                        char_traits_eq_118(
                            LvalueRef::bind(__tmp_97.as_pointer()),
                            LvalueRef::bind(delimiter.as_pointer()),
                        )
                    }))
                } {
                    {
                        let mut __tmp_98 =
                            { ({ char_traits_to_char_type_85(LvalueRef::bind(c.as_pointer())) }) };
                        text.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push((__tmp_98));
                            (*__b0).push(0)
                        })
                    };
                    extracted = true;
                    let __rhs = ({
                        std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind(
                            ({
                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                                )
                            }),
                        ))
                    });
                    (*c.borrow_mut()) = __rhs;
                }
                if ({ std_basic_istream_char__std_char_traits_char__::__is_end({ (*c.borrow()) }) })
                {
                    (*state.borrow_mut()) = (2 as std__Ios_Iostate);
                } else {
                    extracted = true;
                    ({
                        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                            ({
                                std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                    LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                                )
                            }),
                        ))
                    });
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    ({
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    });
                }
                _ => unreachable!(),
            };
            if !(extracted) {
                operator_bitor_assign_44(
                    LvalueRef::bind(state.as_pointer()),
                    (4 as std__Ios_Iostate),
                );
            }
            if (((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32)) {
                ({
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                        { (*state.borrow()) },
                    )
                });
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
        if ({ std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) }) {
            let state: Value<std__Ios_Iostate> = Rc::new(RefCell::new((0 as std__Ios_Iostate)));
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
                ({
                    std_num_get_char__std_istreambuf_iterator_char__std_char_traits_char___::get_3(
                        LvalueRef::bind(
                            ({
                                use_facet_29(LvalueRef::bind(
                                    ({
                                        std_ios_base::_M_getloc(LvalueRef::bind(field_ptr!(
                                            this.with(|__s| __s.__vbase_ptr.clone()),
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
                        LvalueRef::bind(field_ptr!(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                            __base
                        )),
                        LvalueRef::bind(state.as_pointer()),
                        LvalueRef::bind(number.as_pointer()),
                    )
                });
                if ((*number.borrow()) < ((<i32>::MIN) as i64)) {
                    operator_bitor_assign_44(
                        LvalueRef::bind(state.as_pointer()),
                        (4 as std__Ios_Iostate),
                    );
                    let __rhs = <i32>::MIN;
                    value.write(__rhs);
                } else if ((*number.borrow()) > ((<i32>::MAX) as i64)) {
                    operator_bitor_assign_44(
                        LvalueRef::bind(state.as_pointer()),
                        (4 as std__Ios_Iostate),
                    );
                    let __rhs = <i32>::MAX;
                    value.write(__rhs);
                } else {
                    value.write({ ((*number.borrow()) as i32) });
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    ({
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            this.with(|__s| __s.__vbase_ptr.clone()),
                        ))
                    });
                }
                _ => unreachable!(),
            };
            if (((*state.borrow()) as i32) != ((0 as std__Ios_Iostate) as i32)) {
                ({
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                        { (*state.borrow()) },
                    )
                });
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
        ({
            std_basic_istream_char__std_char_traits_char__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_shr_119(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    c: LvalueRef<i8>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_pointer();
    let c = c.as_pointer();
    object!(
        ok,
        std_basic_istream_char__sentry::constructor_1(LvalueRef::bind((in_).clone()), false)
    );
    if ({ std_basic_istream_char__sentry::to_bool(LvalueRef::bind(ok.as_pointer())) }) {
        let mut state: std__Ios_Iostate = (0 as std__Ios_Iostate);
        match ::libcc2rs::catch::<()>(&["..."], || {
            let read: Value<i32> = Rc::new(RefCell::new(
                ({
                    std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                        ({
                            std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                                in_.with(|__s| __s.__vbase_ptr.clone()),
                            ))
                        }),
                    ))
                }),
            ));
            if {
                temporary!(__tmp_99: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(__tmp_99 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                    char_traits_eq_int_type_82(
                        LvalueRef::bind(read.as_pointer()),
                        LvalueRef::bind(__tmp_99.as_pointer()),
                    )
                })
            } {
                state = ({ operator_bitor_43((2 as std__Ios_Iostate), (4 as std__Ios_Iostate)) });
            } else {
                let __rhs = ({ char_traits_to_char_type_85(LvalueRef::bind(read.as_pointer())) });
                c.write(__rhs);
            };
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                ({
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        in_.with(|__s| __s.__vbase_ptr.clone()),
                    ))
                });
            }
            _ => unreachable!(),
        };
        if ((state as i32) != ((0 as std__Ios_Iostate) as i32)) {
            ({
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(in_.with(|__s| __s.__vbase_ptr.clone())),
                    state,
                )
            });
        }
    }
    return LvalueRef::bind((in_).clone());
}
pub fn operator_shr_120(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    text: LvalueRef<Vec<i8>>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_pointer();
    let text = text.as_pointer();
    let mut n: isize = ({
        std_ios_base::width_11(LvalueRef::bind(field_ptr!(
            in_.with(|__s| __s.__vbase_ptr.clone()),
            __base
        )))
    });
    ({
        std_basic_istream_char__std_char_traits_char__::__get_word_41_class__lambda_at_istream_718_1__class__lambda_at_istream_718_1_ ( LvalueRef::bind((in_ ).clone()) , ( if ( n > 0_isize ) { ( n as i64 ) } else { <i64 >::MAX } as isize ) , lambda! ( { let text : Ptr< Vec<i8> > = (text ).clone() ;
} , | | { text.with_mut(|__b0| {(*__b0).clear(); (*__b0).push(0)}) ;
} ) , lambda! ( { let text : Ptr< Vec<i8> > = (text ).clone() ;
} , | mut c : i8 , | { { let mut __tmp_100 = { c  }; text.with_mut(|__b0| {(*__b0).pop(); (*__b0).push((__tmp_100 )); (*__b0).push(0)}) } ;
} ) , )
    });
    return LvalueRef::bind((in_).clone());
}
pub fn getline_121(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    text: LvalueRef<Vec<i8>>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_pointer();
    let text = text.as_pointer();
    ({
        std_basic_istream_char__std_char_traits_char__::__get_line_42_class_std_basic_string_char_(
            LvalueRef::bind((in_).clone()),
            LvalueRef::bind((text).clone()),
            ({
                std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(in_.with(|__s| __s.__vbase_ptr.clone())),
                    ('\n' as i8),
                )
            }),
        )
    });
    return LvalueRef::bind((in_).clone());
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(296)]
pub struct std_basic_iostream_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(104)]
    pub __base: std_basic_istream_char__std_char_traits_char__,
    #[offset(200)]
    #[byte_size(96)]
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
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_ios_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| {
                            field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base)
                        })
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base_1)).clone(),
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
impl Upcast<std_basic_ios_char__std_char_traits_char__>
    for std_basic_iostream_char__std_char_traits_char__
{
    fn upcast(
        __p: Ptr<std_basic_iostream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_ios_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<std_ios_base> for std_basic_iostream_char__std_char_traits_char__ {
    fn upcast(__p: Ptr<std_basic_iostream_char__std_char_traits_char__>) -> Ptr<std_ios_base> {
        (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base))
    }
}
impl Upcast<std_basic_istream_char__std_char_traits_char__>
    for std_basic_iostream_char__std_char_traits_char__
{
    fn upcast(
        __p: Ptr<std_basic_iostream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_istream_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_basic_iostream_char__std_char_traits_char__>
    for std_basic_istream_char__std_char_traits_char__
{
    fn downcast(
        __p: Ptr<std_basic_istream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_iostream_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_basic_iostream_char__std_char_traits_char__>(offset_of_field!(
                std_basic_iostream_char__std_char_traits_char__,
                __base
            ))
        })
    }
}
impl Upcast<std_basic_ostream_char__std_char_traits_char__>
    for std_basic_iostream_char__std_char_traits_char__
{
    fn upcast(
        __p: Ptr<std_basic_iostream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base_1))
    }
}
impl Downcast<std_basic_iostream_char__std_char_traits_char__>
    for std_basic_ostream_char__std_char_traits_char__
{
    fn downcast(
        __p: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_iostream_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_basic_iostream_char__std_char_traits_char__>(offset_of_field!(
                std_basic_iostream_char__std_char_traits_char__,
                __base_1
            ))
        })
    }
}
impl Polymorphic for std_basic_iostream_char__std_char_traits_char__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std_basic_iostream_char__std_char_traits_char__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
impl std_basic_iostream_char__std_char_traits_char__ {}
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
                if __type
                    == ::std::any::TypeId::of::<std_basic_streambuf_char__std_char_traits_char__>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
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
impl Upcast<std_basic_streambuf_char__std_char_traits_char__>
    for std___cpp2rust_stdio_buffer_char_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_stdio_buffer_char_>,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_stdio_buffer_char_>
    for std_basic_streambuf_char__std_char_traits_char__
{
    fn downcast(
        __p: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> Ptr<std___cpp2rust_stdio_buffer_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_stdio_buffer_char_>(offset_of_field!(
                std___cpp2rust_stdio_buffer_char_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___cpp2rust_stdio_buffer_char_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_stdio_buffer_char_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        field!(this, last_).write((-1_i32));
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return if (libcc2rs::c_fflush((this.with(|__s| __s.file_.clone()))) == 0) {
            0
        } else {
            -1_i32
        };
    }
    fn xsgetn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        let mut read: isize = ((libcc2rs::c_fread(
            ((chars).to_any()),
            (1_usize),
            (n as usize),
            (this.with(|__s| __s.file_.clone())),
        )) as isize);
        field!(this, last_).write(if (read > 0_isize) {
            (((elem!(chars, (read - 1_isize)).read()) as u8) as i32)
        } else {
            (-1_i32)
        });
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut c: i32 = (this.with(|__s| __s.file_.clone())).getc();
        return if (c == (-1_i32)) {
            (-1_i32)
        } else {
            (this.with(|__s| __s.file_.clone())).with_mut(|__f| __f.ungetc((c)))
        };
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let __rhs = (this.with(|__s| __s.file_.clone())).getc();
        field!(this, last_).write(__rhs);
        return this.with(|__s| __s.last_);
    }
    fn pbackfail(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_pointer();
        let mut back: i32 = if (c == (-1_i32)) {
            this.with(|__s| __s.last_)
        } else {
            c
        };
        field!(this, last_).write((-1_i32));
        return if (back == (-1_i32)) {
            (-1_i32)
        } else {
            (this.with(|__s| __s.file_.clone())).with_mut(|__f| __f.ungetc((back)))
        };
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        return ((libcc2rs::c_fwrite(
            ((chars).to_any()),
            (1_usize),
            (n as usize),
            (this.with(|__s| __s.file_.clone())),
        )) as isize);
    }
    fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_pointer();
        if (c == (-1_i32)) {
            return if (libcc2rs::c_fflush((this.with(|__s| __s.file_.clone()))) == 0) {
                0
            } else {
                (-1_i32)
            };
        }
        return match (this.with(|__s| __s.file_.clone())).write_stream(&[(c) as u8]) {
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
        field!(this, file_).write(_a0.with(|__s| __s.file_.clone()));
        field!(this, last_).write(_a0.with(|__s| __s.last_));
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
libcc2rs::shared_static!(
    pub static __cpp2rust_cout_buffer_122: Value<std___cpp2rust_stdio_buffer_char_> = {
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
                __cpp2rust_cout_buffer_122.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    pub static cout_124: Value<std_basic_ostream_char__std_char_traits_char__> = {
        let __static: Value<std_basic_ostream_char__std_char_traits_char__> = {
            let __v: Value<std_basic_ostream_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_ostream_char__std_char_traits_char__::constructor_1(
                __v.as_pointer(),
                (field_ptr!(__cpp2rust_cout_buffer_122.with(|v| v.as_pointer()), __base)),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                cout_124.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(112)]
pub struct std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    mode_: std__Ios_Openmode,
    #[offset(72)]
    size_: usize,
    #[offset(80)]
    #[byte_size(24)]
    data_: CxxVector<i8>,
    #[offset(104)]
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
                if __type
                    == ::std::any::TypeId::of::<std_basic_streambuf_char__std_char_traits_char__>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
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
impl Upcast<std_basic_streambuf_char__std_char_traits_char__>
    for std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__
{
    fn upcast(
        __p: Ptr<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>
    for std_basic_streambuf_char__std_char_traits_char__
{
    fn downcast(
        __p: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base)))
    }
}
impl Polymorphic for std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            ({ operator_bitor_41((8 as std__Ios_Openmode), (16 as std__Ios_Openmode)) }),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, mut mode: std__Ios_Openmode) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        field!(this, mode_).write(mode);
        field!(this, size_).write(0_usize);
        CxxVector::construct((field_ptr!(this, data_)), ());
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn str_8(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write({
            let mut __tmp_101 = { ({ ((*this.upgrade().deref()).data_).data() }) };
            let mut __tmp_102 = {
                ({
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end(
                        LvalueRef::bind(this.clone()),
                    )
                })
            };
            let mut __v = Vec::with_capacity((__tmp_102) + 1);
            (__tmp_101).with_slice((__tmp_102), |__s| __v.extend_from_slice(__s));
            __v.push(0);
            __v
        });
        return;
    }
    pub fn str_9(this: LvalueRef<Self>, text: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let text = text.const_cast();
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set(
                LvalueRef::bind(this.clone()),
                (text.decay()),
                { ((*text.upgrade().deref()).len() - 1) },
            )
        });
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if !({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                (8 as std__Ios_Openmode),
            )
        }) {
            return ({ char_traits_eof_81() });
        }
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this.clone()),
            )
        });
        if (({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) == ({
            std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })) {
            return ({ char_traits_eof_81() });
        }
        return ({
            char_traits_to_int_type_83(LvalueRef::bind(
                ({
                    std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }),
            ))
        });
    }
    fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_pointer();
        if !({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                (8 as std__Ios_Openmode),
            )
        }) {
            return (-1_i32 as isize);
        }
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this.clone()),
            )
        });
        return ((({
            std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) - ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })) as i64 as isize);
    }
    fn pbackfail(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if (({
            std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) == ({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })) {
            return ({ char_traits_eof_81() });
        }
        if {
            temporary!(__tmp_103: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_103 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                char_traits_eq_int_type_82(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_103.as_pointer()),
                )
            })
        } {
            ({
                std_basic_streambuf_char__std_char_traits_char__::gbump(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    -1_i32,
                )
            });
            return ({ char_traits_not_eof_125(LvalueRef::bind(c.as_pointer())) });
        }
        let mut same: bool = {
            temporary!(__tmp_104: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_104 = Rc::new(RefCell::new(
                        ({ char_traits_to_char_type_85(LvalueRef::bind(c.as_pointer()),) })
                    ))
                );
                char_traits_eq_118(
                    LvalueRef::bind(__tmp_104.as_pointer()),
                    LvalueRef::bind(
                        ({
                            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                                field_ptr!(this, __base),
                            ))
                        })
                        .offset((-1_i32) as isize),
                    ),
                )
            })
        };
        if (!(same))
            && (!({
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                    LvalueRef::bind(this.clone()),
                    (16 as std__Ios_Openmode),
                )
            }))
        {
            return ({ char_traits_eof_81() });
        }
        ({
            std_basic_streambuf_char__std_char_traits_char__::gbump(
                LvalueRef::bind(field_ptr!(this, __base)),
                -1_i32,
            )
        });
        if !(same) {
            let __rhs = ({ char_traits_to_char_type_85(LvalueRef::bind(c.as_pointer())) });
            ({
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                    this, __base
                )))
            })
            .write(__rhs);
        }
        return (*c.borrow());
    }
    fn overflow(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if !({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                (16 as std__Ios_Openmode),
            )
        }) {
            return ({ char_traits_eof_81() });
        }
        if {
            temporary!(__tmp_105: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_105 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                char_traits_eq_int_type_82(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_105.as_pointer()),
                )
            })
        } {
            return ({ char_traits_not_eof_125(LvalueRef::bind(c.as_pointer())) });
        }
        if (({
            std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        }) == ({
            std_basic_streambuf_char__std_char_traits_char__::epptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })) {
            ({
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                    LvalueRef::bind(this.clone()),
                )
            });
            let mut read: usize = ({
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    ({
                        std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    }),
                    ({
                        std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    }),
                )
            });
            let mut written: usize = ({
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    ({
                        std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    }),
                    ({
                        std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    }),
                )
            });
            CxxVector::resize(
                (field_ptr!(this, data_)).bind_lvalue(),
                ({
                    if (((*this.upgrade().deref()).data_).size() < 256_usize) {
                        512_usize
                    } else {
                        (2_usize).wrapping_mul(((*this.upgrade().deref()).data_).size())
                    }
                }),
            );
            ({
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers ( LvalueRef::bind(this.clone()) , read , written , )
            });
        }
        return ({
            std_basic_streambuf_char__std_char_traits_char__::sputc(
                LvalueRef::bind(field_ptr!(this, __base)),
                ({ char_traits_to_char_type_85(LvalueRef::bind(c.as_pointer())) }),
            )
        });
    }
    fn setbuf(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: isize,
    ) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if (!((chars).is_null())) && (n >= 0_isize) {
            ({
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set(
                    LvalueRef::bind(this.clone()),
                    (chars).clone(),
                    (n as usize),
                )
            });
        }
        return (field_ptr!(this, __base));
    }
    fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_pointer();
        let mut reads: bool = ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                (8 as std__Ios_Openmode),
            )
        }) && ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                (8 as std__Ios_Openmode),
            )
        });
        let mut writes: bool = ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                (16 as std__Ios_Openmode),
            )
        }) && ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                (16 as std__Ios_Openmode),
            )
        });
        if ((!(reads)) && (!(writes)))
            || ((reads) && (writes) && ((from as i32) == ((1 as std__Ios_Seekdir) as i32)))
            || ((!(reads))
                && ({
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                        which,
                        (8 as std__Ios_Openmode),
                    )
                })
                && (!({
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                        which,
                        (16 as std__Ios_Openmode),
                    )
                })))
            || ((!(writes))
                && ({
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                        which,
                        (16 as std__Ios_Openmode),
                    )
                })
                && (!({
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                        which,
                        (8 as std__Ios_Openmode),
                    )
                })))
        {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), (-1_i32 as i64));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this.clone()),
            )
        });
        let mut base: i64 = 0_i64;
        if ((from as i32) == ((2 as std__Ios_Seekdir) as i32)) {
            base = (this.with(|__s| __s.size_) as i64);
        } else if ((from as i32) == ((1 as std__Ios_Seekdir) as i32)) {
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
        let mut target: i64 = (base + offset);
        if (target < 0_i64) || (target > (this.with(|__s| __s.size_) as i64)) {
            return {
                let __v: Value<std_fpos___mbstate_t_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fpos___mbstate_t_::constructor_2(__v.as_pointer(), (-1_i32 as i64));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        let mut read: usize = ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                ({
                    std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }),
                ({
                    std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }),
            )
        });
        let mut written: usize = ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                ({
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }),
                ({
                    std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }),
            )
        });
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this.clone()),
                if reads { (target as usize) } else { read },
                if writes { (target as usize) } else { written },
            )
        });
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
        return ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff_virtual(
                LvalueRef::bind(this.clone()),
                ({ std_fpos___mbstate_t_::to_i64(LvalueRef::bind(position.as_pointer())) }),
                (0 as std__Ios_Seekdir),
                which,
            )
        });
    }
    fn __is(mut mode: std__Ios_Openmode, mut bit: std__Ios_Openmode) -> bool {
        return ((({ operator_bitand_40(mode, bit) }) as i32)
            != (((0) as std__Ios_Openmode) as i32));
    }
    fn __has(this: LvalueRef<Const<Self>>, mut bit: std__Ios_Openmode) -> bool {
        let this = this.const_cast();
        return ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                this.with(|__s| __s.mode_),
                bit,
            )
        });
    }
    fn __offset(mut begin: Ptr<i8>, mut next: Ptr<i8>) -> usize {
        return (((next - begin) as i64) as usize);
    }
    fn __end(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut written: usize = ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                ({
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }),
                ({
                    std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        field_ptr!(this, __base),
                    ))
                }),
            )
        });
        return if (written > this.with(|__s| __s.size_)) {
            written
        } else {
            this.with(|__s| __s.size_)
        };
    }
    fn __update(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut end: usize = ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end(
                LvalueRef::bind(this.clone()),
            )
        });
        if (end != this.with(|__s| __s.size_)) {
            field!(this, size_).write(end);
        }
        if ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                (8 as std__Ios_Openmode),
            )
        }) {
            let mut read: usize = ({
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    ({
                        std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    }),
                    ({
                        std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                            field_ptr!(this, __base),
                        ))
                    }),
                )
            });
            let mut data: Ptr<i8> = ({ ((*this.upgrade().deref()).data_).data() });
            ({
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    data.offset((read) as isize),
                    data.offset((this.with(|__s| __s.size_)) as isize),
                )
            });
        }
    }
    fn __set_pointers(this: LvalueRef<Self>, mut read: usize, mut written: usize) {
        let this = this.as_pointer();
        let mut data: Ptr<i8> = ({ ((*this.upgrade().deref()).data_).data() });
        if ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                (8 as std__Ios_Openmode),
            )
        }) {
            ({
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    data.offset((read) as isize),
                    data.offset((this.with(|__s| __s.size_)) as isize),
                )
            });
        }
        if ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind(this.clone()),
                (16 as std__Ios_Openmode),
            )
        }) {
            ({
                std_basic_streambuf_char__std_char_traits_char__::setp(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    (data).clone(),
                    { data.offset((((*this.upgrade().deref()).data_).size()) as isize) },
                )
            });
            'loop_: while (written > 0_usize) {
                let mut count: i32 = if (written > ((1 << 30) as usize)) {
                    (1 << 30)
                } else {
                    (written as i32)
                };
                ({
                    std_basic_streambuf_char__std_char_traits_char__::pbump(
                        LvalueRef::bind(field_ptr!(this, __base)),
                        count,
                    )
                });
                written = { (written).wrapping_sub((count as usize)) };
            }
        }
    }
    fn __set(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        object!(data, (CxxVector<i8>), |data| CxxVector::construct(
            (data.clone()),
            ((if (n < 1_usize) { 1_usize } else { n }),)
        ));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    ({ (*data.borrow()).element((i)) }).write((elem!(chars, i).read()));
                }
                i.prefix_inc();
            }
        }
        Swappable::swap(
            (field_ptr!(this, data_)).bind_lvalue(),
            (data.as_pointer()).bind_lvalue(),
        );
        field!(this, size_).write(n);
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this.clone()),
                0_usize,
                if ({
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                        this.with(|__s| __s.mode_),
                        ({ operator_bitor_41((2 as std__Ios_Openmode), (1 as std__Ios_Openmode)) }),
                    )
                }) {
                    n
                } else {
                    0_usize
                },
            )
        });
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(304)]
pub struct std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(96)]
    pub __base: std_basic_ostream_char__std_char_traits_char__,
    #[offset(192)]
    #[byte_size(112)]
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
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_ios_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| {
                            field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base)
                        })
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_basic_ios_char__std_char_traits_char__>
    for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__
{
    fn upcast(
        __p: Ptr<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    ) -> Ptr<std_basic_ios_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<std_ios_base>
    for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__
{
    fn upcast(
        __p: Ptr<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    ) -> Ptr<std_ios_base> {
        (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base))
    }
}
impl Upcast<std_basic_ostream_char__std_char_traits_char__>
    for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__
{
    fn upcast(
        __p: Ptr<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    ) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>
    for std_basic_ostream_char__std_char_traits_char__
{
    fn downcast(
        __p: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    ) -> Ptr<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__, __base)))
    }
}
impl Polymorphic for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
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
            (16 as std__Ios_Openmode),
        );
        ({
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                (field_ptr!(field_ptr!(this, buffer_), __base)),
            )
        });
    }
    pub fn rdbuf(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__> {
        let this = this.const_cast();
        return (field_ptr!(this, buffer_));
    }
    pub fn str_12(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_8(
                LvalueRef::bind(field_ptr!(this, buffer_)),
                __return.clone(),
            )
        });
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
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct UpperCase {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    #[byte_size(8)]
    to_: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    #[offset(72)]
    count_: i32,
}
impl UpperCase {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<UpperCase>(c"9UpperCase"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<UpperCase>(offset_of_field!(UpperCase, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<UpperCase>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std_basic_streambuf_char__std_char_traits_char__>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<UpperCase>(offset_of_field!(UpperCase, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<UpperCase>(offset_of_field!(UpperCase, __base));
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
                UpperCase::sync(LvalueRef::bind(
                    (__this.as_pointer())
                        .derived_ptr::<UpperCase>(offset_of_field!(UpperCase, __base)),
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
                UpperCase::overflow(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<UpperCase>(offset_of_field!(UpperCase, __base)),
                    ),
                    __a0,
                )
            },
        };
    pub fn overflow_virtual(this: LvalueRef<UpperCase>, __a0: i32) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn sync_virtual(this: LvalueRef<UpperCase>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_basic_streambuf_char__std_char_traits_char__> for UpperCase {
    fn upcast(__p: Ptr<UpperCase>) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<UpperCase> for std_basic_streambuf_char__std_char_traits_char__ {
    fn downcast(__p: Ptr<std_basic_streambuf_char__std_char_traits_char__>) -> Ptr<UpperCase> {
        (__p).map_non_null(|__p| __p.derived_ptr::<UpperCase>(offset_of_field!(UpperCase, __base)))
    }
}
impl Polymorphic for UpperCase {
    fn dynamic_cast<__D: 'static>(__p: Ptr<UpperCase>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl UpperCase {
    fn delete_virtual(__p: Ptr<UpperCase>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl UpperCase {
    fn destroy_virtual(this: LvalueRef<UpperCase>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl UpperCase {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut to: Ptr<std_basic_streambuf_char__std_char_traits_char__>,
    ) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&UpperCase::__VTABLE_0));
        field!(this, to_).write((to).clone());
        field!(this, count_).write(0);
    }
    pub fn count(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.count_);
    }
    fn overflow(this: LvalueRef<Self>, c: i32) -> i32 {
        let this = this.as_pointer();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        if {
            temporary!(__tmp_106: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_106 = Rc::new(RefCell::new(({ char_traits_eof_81() }))));
                char_traits_eq_int_type_82(
                    LvalueRef::bind(c.as_pointer()),
                    LvalueRef::bind(__tmp_106.as_pointer()),
                )
            })
        } {
            return ({ char_traits_not_eof_125(LvalueRef::bind(c.as_pointer())) });
        }
        field!(this, count_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return ({
            std_basic_streambuf_char__std_char_traits_char__::sputc(
                LvalueRef::bind(this.with(|__s| __s.to_.clone())),
                {
                    (if ((*c.borrow()) >= (('a' as i8) as i32))
                        && ((*c.borrow()) <= (('z' as i8) as i32))
                    {
                        ((*c.borrow()) - 32)
                    } else {
                        (*c.borrow())
                    } as i8)
                },
            )
        });
    }
    fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                this.with(|__s| __s.to_.clone()),
            ))
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<UpperCase>>) {
        let _a0 = _a0.const_cast();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&UpperCase::__VTABLE_0));
        field!(this, to_).write(_a0.with(|__s| __s.to_.clone()));
        field!(this, count_).write(_a0.with(|__s| __s.count_));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<UpperCase>) {
        let _a0 = _a0.as_pointer();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&UpperCase::__VTABLE_0));
        field!(this, to_).write({ (*_a0.upgrade().deref()).to_.clone() });
        field!(this, count_).write({ (*_a0.upgrade().deref()).count_ });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(88)]
pub struct Tee {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    #[byte_size(24)]
    to_: CxxVector<Ptr<std_basic_streambuf_char__std_char_traits_char__>>,
}
impl Tee {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<Tee>(c"3Tee"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<Tee>(offset_of_field!(Tee, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<Tee>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std_basic_streambuf_char__std_char_traits_char__>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<Tee>(offset_of_field!(Tee, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<Tee>(offset_of_field!(Tee, __base));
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
                Tee::xsputn(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<Tee>(offset_of_field!(Tee, __base)),
                    ),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| {
                Tee::overflow(
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<Tee>(offset_of_field!(Tee, __base)),
                    ),
                    __a0,
                )
            },
        };
    pub fn overflow_virtual(this: LvalueRef<Tee>, __a0: i32) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn xsputn_virtual(this: LvalueRef<Tee>, __a0: Ptr<i8>, __a1: isize) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
            __a1,
        )
    }
}
impl Upcast<std_basic_streambuf_char__std_char_traits_char__> for Tee {
    fn upcast(__p: Ptr<Tee>) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Tee> for std_basic_streambuf_char__std_char_traits_char__ {
    fn downcast(__p: Ptr<std_basic_streambuf_char__std_char_traits_char__>) -> Ptr<Tee> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Tee>(offset_of_field!(Tee, __base)))
    }
}
impl Polymorphic for Tee {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Tee>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Tee {
    fn delete_virtual(__p: Ptr<Tee>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Tee {
    fn destroy_virtual(this: LvalueRef<Tee>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Tee {
    pub fn constructor_1(
        this: Ptr<Self>,
        to: ParameterObject<CxxVector<Ptr<std_basic_streambuf_char__std_char_traits_char__>>>,
    ) {
        let to = to.as_pointer();
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Tee::__VTABLE_0));
        CxxVector::construct(
            (field_ptr!(this, to_)),
            (((to).clone()).bind_lvalue_const(),),
        );
    }
    fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_pointer();
        {
            let __begin1: Value<
                RandomAccessIterator<Ptr<std_basic_streambuf_char__std_char_traits_char__>>,
            > = Rc::new(RefCell::new(((*this.upgrade().deref()).to_).begin()));
            let __end1: Value<
                RandomAccessIterator<Ptr<std_basic_streambuf_char__std_char_traits_char__>>,
            > = Rc::new(RefCell::new(((*this.upgrade().deref()).to_).end()));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__> =
                    ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read());
                ({
                    std_basic_streambuf_char__std_char_traits_char__::sputc(
                        LvalueRef::bind((buffer).clone()),
                        (c as i8),
                    )
                });
            }
        }
        return c;
    }
    fn xsputn(this: LvalueRef<Self>, mut chars: Ptr<i8>, mut n: isize) -> isize {
        let this = this.as_pointer();
        {
            let __begin1: Value<
                RandomAccessIterator<Ptr<std_basic_streambuf_char__std_char_traits_char__>>,
            > = Rc::new(RefCell::new(((*this.upgrade().deref()).to_).begin()));
            let __end1: Value<
                RandomAccessIterator<Ptr<std_basic_streambuf_char__std_char_traits_char__>>,
            > = Rc::new(RefCell::new(((*this.upgrade().deref()).to_).end()));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let mut buffer: Ptr<std_basic_streambuf_char__std_char_traits_char__> =
                    ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read());
                ({
                    std_basic_streambuf_char__std_char_traits_char__::sputn(
                        LvalueRef::bind((buffer).clone()),
                        (chars).clone(),
                        n,
                    )
                });
            }
        }
        return n;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Tee>>) {
        let _a0 = _a0.const_cast();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Tee::__VTABLE_0));
        CxxVector::construct(
            (field_ptr!(this, to_)),
            ((field_ptr!(_a0, to_)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Tee>) {
        let _a0 = _a0.as_pointer();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Tee::__VTABLE_0));
        CxxVector::construct(
            (field_ptr!(this, to_)),
            ((field_ptr!(_a0, to_)).bind_rvalue(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(120)]
pub struct Source {
    #[offset(0)]
    #[byte_size(64)]
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    #[offset(64)]
    pub blocks: i32,
    #[offset(72)]
    #[byte_size(32)]
    data_: Vec<i8>,
    #[offset(104)]
    at_: usize,
    #[offset(112)]
    #[byte_size(4)]
    #[array_len(4)]
    block_: Box<[i8]>,
}
impl Source {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<Source>(c"6Source"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<Source>(offset_of_field!(Source, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<Source>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std_basic_streambuf_char__std_char_traits_char__>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<Source>(offset_of_field!(Source, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<Source>(offset_of_field!(Source, __base));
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
                Source::underflow(LvalueRef::bind(
                    (__this.as_pointer()).derived_ptr::<Source>(offset_of_field!(Source, __base)),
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
    pub fn underflow_virtual(this: LvalueRef<Source>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std_basic_streambuf_char__std_char_traits_char__> for Source {
    fn upcast(__p: Ptr<Source>) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Source> for std_basic_streambuf_char__std_char_traits_char__ {
    fn downcast(__p: Ptr<std_basic_streambuf_char__std_char_traits_char__>) -> Ptr<Source> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Source>(offset_of_field!(Source, __base)))
    }
}
impl Polymorphic for Source {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Source>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Source {
    fn delete_virtual(__p: Ptr<Source>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Source {
    fn destroy_virtual(this: LvalueRef<Source>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Source {
    pub fn constructor_1(this: Ptr<Self>, data: LvalueRef<Const<Vec<i8>>>) {
        let data = data.const_cast();
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Source::__VTABLE_0));
        field!(this, blocks).write(0);
        field!(this, data_).write((*data.upgrade().deref()).clone());
        field!(this, at_).write(0_usize);
        field!(this, block_).write((0..4).map(|_| 0_i8).collect::<Box<[i8]>>());
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut n: usize = ((libcc2rs::min(
            (::std::mem::size_of::<[i8; 4]>() as u64),
            ({
                ((((*this.upgrade().deref()).data_).len() - 1) as u64)
                    .wrapping_sub((this.with(|__s| __s.at_) as u64))
            }),
        )) as usize);
        if (n == 0_usize) {
            return (-1_i32);
        }
        field!(this, blocks).with_mut(|__v| {
            __v.prefix_inc();
        });
        ({
            basic_string_copy_126(
                LvalueRef::bind(field_ref!(this, data_).as_pointer()),
                array_field_ptr!(this, block_),
                n,
                this.with(|__s| __s.at_),
            )
        });
        field!(this, at_).write({ (this.with(|__s| __s.at_)).wrapping_add(n) });
        ({
            std_basic_streambuf_char__std_char_traits_char__::setg(
                LvalueRef::bind(field_ptr!(this, __base)),
                array_field_ptr!(this, block_),
                array_field_ptr!(this, block_),
                array_field_ptr!(this, block_).offset((n) as isize),
            )
        });
        return (((({
            std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(field_ptr!(
                this, __base
            )))
        })
        .read()) as u8) as i32);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Source>>) {
        let _a0 = _a0.const_cast();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Source::__VTABLE_0));
        field!(this, blocks).write(_a0.with(|__s| __s.blocks));
        field!(this, data_).write(((*_a0.upgrade().deref()).data_).clone());
        field!(this, at_).write(_a0.with(|__s| __s.at_));
        field!(this, block_).write(Box::<[_]>::from(std::array::from_fn::<_, 4, _>(
            |__i: usize| (*_a0.upgrade().deref()).block_[(__i) as usize],
        )));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Source>) {
        let _a0 = _a0.as_pointer();
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Source::__VTABLE_0));
        field!(this, blocks).write({ (*_a0.upgrade().deref()).blocks });
        field!(this, data_)
            .write(field!(_a0, data_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, at_).write({ (*_a0.upgrade().deref()).at_ });
        field!(this, block_).write(Box::<[_]>::from(std::array::from_fn::<_, 4, _>(
            |__i: usize| (*_a0.upgrade().deref()).block_[(__i) as usize],
        )));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(128)]
struct Logger_Buffer {
    #[offset(0)]
    #[byte_size(112)]
    pub __base: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
    #[offset(112)]
    #[byte_size(8)]
    out_: Ptr<std_basic_ostream_char__std_char_traits_char__>,
    #[offset(120)]
    lines_: i32,
}
impl Logger_Buffer {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<Logger_Buffer>(c"N6Logger6BufferE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base)).derived_ptr::<Logger_Buffer>(offset_of_field!(Logger_Buffer, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<Logger_Buffer>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    >()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                if __type
                    == ::std::any::TypeId::of::<std_basic_streambuf_char__std_char_traits_char__>()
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
                let __p = (__this).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base)).derived_ptr::<Logger_Buffer>(offset_of_field!(Logger_Buffer, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base)).derived_ptr::<Logger_Buffer>(offset_of_field!(Logger_Buffer, __base));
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
                Logger_Buffer::sync(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base)).derived_ptr::<Logger_Buffer>(offset_of_field!(Logger_Buffer, __base))), )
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
    pub fn sync_virtual(this: LvalueRef<Logger_Buffer>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)),
        ))
    }
}
impl Upcast<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>
    for Logger_Buffer
{
    fn upcast(
        __p: Ptr<Logger_Buffer>,
    ) -> Ptr<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Logger_Buffer>
    for std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__
{
    fn downcast(
        __p: Ptr<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> Ptr<Logger_Buffer> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<Logger_Buffer>(offset_of_field!(Logger_Buffer, __base))
        })
    }
}
impl Upcast<std_basic_streambuf_char__std_char_traits_char__> for Logger_Buffer {
    fn upcast(__p: Ptr<Logger_Buffer>) -> Ptr<std_basic_streambuf_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<Logger_Buffer> for std_basic_streambuf_char__std_char_traits_char__ {
    fn downcast(__p: Ptr<std_basic_streambuf_char__std_char_traits_char__>) -> Ptr<Logger_Buffer> {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>(offset_of_field!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base)).derived_ptr::<Logger_Buffer>(offset_of_field!(Logger_Buffer, __base)))
    }
}
impl Polymorphic for Logger_Buffer {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Logger_Buffer>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Logger_Buffer {
    fn delete_virtual(__p: Ptr<Logger_Buffer>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Logger_Buffer {
    fn destroy_virtual(this: LvalueRef<Logger_Buffer>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Logger_Buffer {
    pub fn constructor_1(
        this: Ptr<Self>,
        out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let out = out.as_pointer();
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_1(
            field_ptr!(this, __base),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&Logger_Buffer::__VTABLE_0));
        field!(this, out_).write((out).clone());
        field!(this, lines_).write(0);
    }
    pub fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        ({ Logger_Buffer::put(LvalueRef::bind(this.clone())) });
        return 0;
    }
    fn put(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_107: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let _out: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
                    operator_shl_114(
                        LvalueRef::bind(
                            ({
                                std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
                                    LvalueRef::bind(
                                        ({
                                            operator_shl_114(
                                                LvalueRef::bind(
                                                    (this.with(|__s| __s.out_.clone())).clone(),
                                                ),
                                                Ptr::<i8>::from_string_literal(b"["),
                                            )
                                        })
                                        .as_pointer(),
                                    ),
                                    field!(this, lines_).with_mut(|__v| __v.prefix_inc().clone()),
                                )
                            })
                            .as_pointer(),
                        ),
                        Ptr::<i8>::from_string_literal(b"] "),
                    )
                })
                .as_pointer();
                temporary!(
                    __tmp_107,
                    ({
                        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_8(
                            LvalueRef::bind(field_ptr!(this, __base)),
                            __tmp_107.as_pointer(),
                        )
                    })
                );
                operator_shl_116(
                    LvalueRef::bind(_out),
                    LvalueRef::bind(__tmp_107.as_pointer()),
                )
            })
        };
        {
            temporary!(__tmp_108: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_108 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_9(
                    LvalueRef::bind(field_ptr!(this, __base)),
                    LvalueRef::bind(__tmp_108.as_pointer()),
                )
            })
        };
        ({
            std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                (this.with(|__s| __s.out_.clone())).clone(),
            ))
        });
    }
}
impl Destructible for Logger_Buffer {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&Logger_Buffer::__VTABLE_0));
        if (({
            std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(field_ptr!(
                field_ptr!(this, __base),
                __base
            )))
        }) != ({
            std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(field_ptr!(
                field_ptr!(this, __base),
                __base
            )))
        })) {
            ({ Logger_Buffer::put(LvalueRef::bind(this.clone())) });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(320)]
pub struct Logger {
    #[offset(0)]
    #[byte_size(8)]
    pub __vbase_ptr: Ptr<std_basic_ios_char__std_char_traits_char__>,
    #[offset(8)]
    #[byte_size(88)]
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    #[offset(96)]
    #[byte_size(96)]
    pub __base: std_basic_ostream_char__std_char_traits_char__,
    #[offset(192)]
    #[byte_size(128)]
    buffer_: Logger_Buffer,
}
impl Logger {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<Logger>(c"6Logger"),
        __cast: |__this, __type| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<Logger>(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Logger>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_ios_base>() {
                return Some(Box::new(
                    (__p)
                        .map_non_null(|__p| {
                            field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base)
                        })
                        .clone(),
                ));
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<Logger>(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner::<Logger>(
                &(__this).derived_ptr::<std_basic_ios_char__std_char_traits_char__>(
                    offset_of_field!(std_basic_ios_char__std_char_traits_char__, __base),
                ),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Upcast<std_basic_ios_char__std_char_traits_char__> for Logger {
    fn upcast(__p: Ptr<Logger>) -> Ptr<std_basic_ios_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| __p.with(|__s| __s.__vbase_ptr.clone()))
    }
}
impl Upcast<std_ios_base> for Logger {
    fn upcast(__p: Ptr<Logger>) -> Ptr<std_ios_base> {
        (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base))
    }
}
impl Upcast<std_basic_ostream_char__std_char_traits_char__> for Logger {
    fn upcast(__p: Ptr<Logger>) -> Ptr<std_basic_ostream_char__std_char_traits_char__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Logger> for std_basic_ostream_char__std_char_traits_char__ {
    fn downcast(__p: Ptr<std_basic_ostream_char__std_char_traits_char__>) -> Ptr<Logger> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Logger>(offset_of_field!(Logger, __base)))
    }
}
impl Polymorphic for Logger {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Logger>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Logger {
    fn delete_virtual(__p: Ptr<Logger>) {
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Logger {
    fn destroy_virtual(this: LvalueRef<Logger>) {
        let __p = this.as_pointer();
        let __p =
            (__p).map_non_null(|__p| field_ptr!(__p.with(|__s| __s.__vbase_ptr.clone()), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Logger {
    pub fn constructor_1(
        this: Ptr<Self>,
        out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        Self::constructor_1_base(this, true, out)
    }
    pub fn constructor_1_base(
        this: Ptr<Self>,
        __complete: bool,
        out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let out = out.as_pointer();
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
        (field_ptr!((field_ptr!(this, __base)), __vbase_ptr))
            .write(this.clone().with(|__s| __s.__vbase_ptr.clone()));
        std_basic_ostream_char__std_char_traits_char__::constructor_1_base(
            field_ptr!(this, __base),
            false,
            Ptr::<std_basic_streambuf_char__std_char_traits_char__>::null(),
        );
        VirtualBase::set_owner(
            this.clone().with(|__s| __s.__vbase_ptr.clone()),
            this.clone(),
        );
        field!(
            field!(this.with(|__s| __s.__vbase_ptr.clone()), __base),
            __vptr
        )
        .write(VPtr::new(&Logger::__VTABLE_0));
        Logger_Buffer::constructor_1(field_ptr!(this, buffer_), LvalueRef::bind((out).clone()));
        ({
            std_basic_ios_char__std_char_traits_char__::rdbuf_17(
                LvalueRef::bind(this.with(|__s| __s.__vbase_ptr.clone())),
                (field_ptr!(field_ptr!(field_ptr!(this, buffer_), __base), __base)),
            )
        });
    }
}
pub fn operator_shr_127(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    p: LvalueRef<Point>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_pointer();
    let p = p.as_pointer();
    let comma: Value<i8> = Rc::new(RefCell::new(0_i8));
    return LvalueRef::bind(
        ({
            std_basic_istream_char__std_char_traits_char__::operator_shr_9(
                LvalueRef::bind(
                    ({
                        operator_shr_119(
                            LvalueRef::bind(
                                ({
                                    std_basic_istream_char__std_char_traits_char__::operator_shr_9(
                                        LvalueRef::bind((in_).clone()),
                                        LvalueRef::bind(field_ptr!(p, x)),
                                    )
                                })
                                .as_pointer(),
                            ),
                            LvalueRef::bind(comma.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind(field_ptr!(p, y)),
            )
        })
        .as_pointer(),
    );
}
pub fn operator_shl_128(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    p: LvalueRef<Const<Point>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_pointer();
    let p = p.const_cast();
    {
        let __chain0: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
            operator_shl_113(
                LvalueRef::bind(
                    ({
                        std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
                            LvalueRef::bind(
                                ({ operator_shl_113(LvalueRef::bind((out).clone()), ('(' as i8)) })
                                    .as_pointer(),
                            ),
                            p.with(|__s| __s.x),
                        )
                    })
                    .as_pointer(),
                ),
                (',' as i8),
            )
        })
        .as_pointer();
        return LvalueRef::bind(
            ({
                operator_shl_113(
                    LvalueRef::bind(
                        ({
                            std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
                                LvalueRef::bind((__chain0).clone()),
                                p.with(|__s| __s.y),
                            )
                        })
                        .as_pointer(),
                    ),
                    (')' as i8),
                )
            })
            .as_pointer(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut old: Ptr<std_basic_streambuf_char__std_char_traits_char__> = ({
        std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind({
            (*cout_124.with(Value::clone).borrow()).__vbase_ptr.clone()
        }))
    });
    object!(upper, UpperCase::constructor_1((old).clone()));
    ({
        std_basic_ios_char__std_char_traits_char__::rdbuf_17(
            LvalueRef::bind({ (*cout_124.with(Value::clone).borrow()).__vbase_ptr.clone() }),
            (field_ptr!(upper.as_pointer(), __base)),
        )
    });
    operator_shl_114(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
                    LvalueRef::bind(
                        ({
                            operator_shl_114(
                                LvalueRef::bind(cout_124.with(|v| v.as_pointer())),
                                Ptr::<i8>::from_string_literal(b"hello "),
                            )
                        })
                        .as_pointer(),
                    ),
                    42,
                )
            })
            .as_pointer(),
        ),
        Ptr::<i8>::from_string_literal(b"\n"),
    );
    ({
        std_basic_ios_char__std_char_traits_char__::rdbuf_17(
            LvalueRef::bind({ (*cout_124.with(Value::clone).borrow()).__vbase_ptr.clone() }),
            (old).clone(),
        )
    });
    assert!((({ UpperCase::count(LvalueRef::bind(upper.as_pointer()),) }) == 9));
    object!(
        copy,
        std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    object!(tee, (Tee), |tee| {
        temporary!(__tmp_109: Value<CxxVector<Ptr< std_basic_streambuf_char__std_char_traits_char__ >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Tee::constructor_1(tee.clone(), ParameterObject::bind(temporary!(__tmp_109, CxxVector::construct((__tmp_109.as_pointer()), (((Rc::new(RefCell::new(CxxInitializerList::new(((Rc::new(RefCell::new(Box::<[_]>::from( [ ( { std_basic_ios_char__std_char_traits_char__::rdbuf_16 ( LvalueRef::bind({ (*cout_124.with(Value::clone).borrow()) . __vbase_ptr .clone() } ) , ) } ) , (( { std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::rdbuf ( LvalueRef::bind(copy .as_pointer() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ] ) ))).decay() ), 2) ))).as_pointer()).bind_parameter_object(),)) )) )
    });
    object!(
        both,
        std_basic_ostream_char__std_char_traits_char__::constructor_1(
            (field_ptr!(tee.as_pointer(), __base))
        )
    );
    {
        temporary!(__tmp_110: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_basic_ostream_char__std_char_traits_char__::operator_shl_3(
            LvalueRef::bind(
                ({
                    let _out: Ptr<std_basic_ostream_char__std_char_traits_char__> = ({
                        operator_shl_114(
                            LvalueRef::bind(both.as_pointer()),
                            Ptr::<i8>::from_string_literal(b"both "),
                        )
                    })
                    .as_pointer();
                    temporary!(__tmp_110 = Rc::new(RefCell::new(Point { x: 1, y: 2 })));
                    operator_shl_128(
                        LvalueRef::bind(_out),
                        LvalueRef::bind(__tmp_110.as_pointer()),
                    )
                })
                .as_pointer(),
            ),
            FnPtr::<
                fn(
                    LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
                ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
            >::new(endl_117),
        )
    };
    {
        temporary!(__tmp_112: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_112,
                ({
                    std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_12 ( LvalueRef::bind(copy .as_pointer() ) , __tmp_112.as_pointer() , )
                })
            ),)
            {
                (__tmp_111,) => {
                    (Ptr::<i8>::from_string_literal(b"both (1,2)\n")).with_c_str(|__s| {
                        (*__tmp_111.upgrade().deref())
                            [..(*__tmp_111.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    object!(source, (Source), |source| {
        temporary!(__tmp_113: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Source::constructor_1(
            source.clone(),
            LvalueRef::bind(temporary!(
                __tmp_113 = Rc::new(RefCell::new({
                    let mut __bytes =
                        (Ptr::<i8>::from_string_literal(b"12,34 hello world\nend")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
        )
    });
    object!(
        in_,
        std_basic_istream_char__std_char_traits_char__::constructor_1(
            (field_ptr!(source.as_pointer(), __base))
        )
    );
    let point: Value<Point> = Rc::new(RefCell::new(<Point>::default()));
    let word: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_word = DestroyGuard::new(&word);
    let rest: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_rest = DestroyGuard::new(&rest);
    operator_shr_120(
        LvalueRef::bind(
            ({
                operator_shr_127(
                    LvalueRef::bind(in_.as_pointer()),
                    LvalueRef::bind(point.as_pointer()),
                )
            })
            .as_pointer(),
        ),
        LvalueRef::bind(word.as_pointer()),
    );
    assert!(
        ({
            ({ (*point.borrow()).x } == 12)
                && ({ (*point.borrow()).y } == 34)
                && ((Ptr::<i8>::from_string_literal(b"hello")).with_c_str(|__s| {
                    (*word.borrow())[..(*word.borrow()).len().saturating_sub(1)] == *__s
                }))
        })
    );
    ({
        getline_121(
            LvalueRef::bind(in_.as_pointer()),
            LvalueRef::bind(rest.as_pointer()),
        )
    });
    assert!(
        ({
            ((Ptr::<i8>::from_string_literal(b" world")).with_c_str(|__s| {
                (*rest.borrow())[..(*rest.borrow()).len().saturating_sub(1)] == *__s
            })) && ({
                std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind({
                    (*in_.borrow()).__vbase_ptr.clone()
                }))
            })
        })
    );
    ({
        getline_121(
            LvalueRef::bind(in_.as_pointer()),
            LvalueRef::bind(rest.as_pointer()),
        )
    });
    assert!(
        ({
            ((Ptr::<i8>::from_string_literal(b"end")).with_c_str(|__s| {
                (*rest.borrow())[..(*rest.borrow()).len().saturating_sub(1)] == *__s
            })) && ({
                std_basic_ios_char__std_char_traits_char__::eof(LvalueRef::bind({
                    (*in_.borrow()).__vbase_ptr.clone()
                }))
            }) && ({ (*source.borrow()).blocks } == 6)
        })
    );
    assert!(
        ({
            std_basic_ios_char__std_char_traits_char__::operator_not(LvalueRef::bind(
                ({
                    getline_121(
                        LvalueRef::bind(in_.as_pointer()),
                        LvalueRef::bind(rest.as_pointer()),
                    )
                })
                .as_pointer()
                .with(|__s| __s.__vbase_ptr.clone()),
            ))
        })
    );
    object!(
        lines,
        std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    {
        object!(
            log,
            Logger::constructor_1(LvalueRef::bind(field_ptr!(lines.as_pointer(), __base)))
        );
        std_basic_ostream_char__std_char_traits_char__::operator_shl_3(
            LvalueRef::bind(
                ({
                    std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
                        LvalueRef::bind(
                            ({
                                operator_shl_114(
                                    LvalueRef::bind(field_ptr!(log.as_pointer(), __base)),
                                    Ptr::<i8>::from_string_literal(b"first "),
                                )
                            })
                            .as_pointer(),
                        ),
                        1,
                    )
                })
                .as_pointer(),
            ),
            FnPtr::<
                fn(
                    LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
                ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
            >::new(endl_117),
        );
        std_basic_ostream_char__std_char_traits_char__::operator_shl_3(
            LvalueRef::bind(
                ({
                    operator_shl_114(
                        LvalueRef::bind(field_ptr!(log.as_pointer(), __base)),
                        Ptr::<i8>::from_string_literal(b"second"),
                    )
                })
                .as_pointer(),
            ),
            FnPtr::<
                fn(
                    LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
                ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
            >::new(endl_117),
        );
        operator_shl_114(
            LvalueRef::bind(field_ptr!(log.as_pointer(), __base)),
            Ptr::<i8>::from_string_literal(b"last"),
        );
    }
    {
        temporary!(__tmp_115: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_115,
                ({
                    std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_12 ( LvalueRef::bind(lines .as_pointer() ) , __tmp_115.as_pointer() , )
                })
            ),)
            {
                (__tmp_114,) => {
                    (Ptr::<i8>::from_string_literal(b"[1] first 1\n[2] second\n[3] last"))
                        .with_c_str(|__s| {
                            (*__tmp_114.upgrade().deref())
                                [..(*__tmp_114.upgrade().deref()).len().saturating_sub(1)]
                                == *__s
                        })
                }
            })
        )
    };
    return 0;
}
pub fn basic_string_construct_107(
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
    'loop_: while ({
        operator_ne_0(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            {
                let mut __tmp_116 = {
                    ((( { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).as_pointer().read())
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_116));
                    (*__b0).push(0)
                })
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_rbegin_108(
    self_: LvalueRef<Vec<i8>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_117: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_117 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay()).to_last()) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_rend_109(
    self_: LvalueRef<Vec<i8>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_118: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_118 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay())) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_insert_112(
    __return: Ptr<RandomAccessIterator<i8>>,
    self_: LvalueRef<Vec<i8>>,
    position: ParameterObject<RandomAccessIterator<i8>>,
    mut c: i8,
) {
    let position = position.as_pointer();
    let self_ = self_.as_pointer();
    let mut pos: usize = {
        temporary!(__tmp_120: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ((match (temporary!(
            __tmp_120 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_.decay()))))
        ),)
        {
            (__tmp_119,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((position).clone()).bind_lvalue_const(),
                    ((__tmp_119).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }) as usize)
    };
    {
        let mut __tmp_121 = {
            vec![(c); (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>()
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars((pos), (__tmp_121).chars()));
    };
    {
        temporary!(__tmp_122: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new((pos as isize)));
            Addition::addition(
                (__return.clone()),
                (temporary!(
                    __tmp_122 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_.decay()))))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn basic_string_copy_126(
    self_: LvalueRef<Const<Vec<i8>>>,
    mut to: Ptr<i8>,
    mut n: usize,
    mut pos: usize,
) -> usize {
    let self_ = self_.const_cast();
    if ({ pos } > { ((*self_.upgrade().deref()).len() - 1) }) {
        std::process::abort();
    }
    n = ((libcc2rs::min(
        (n as u64),
        ({ (((*self_.upgrade().deref()).len() - 1) as u64).wrapping_sub((pos as u64)) }),
    )) as usize);
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < n) {
            'for_body: {
                elem!(to, i).write((index!(self_, (pos).wrapping_add(i)).read()));
            }
            i.prefix_inc();
        }
    }
    return n;
}
pub fn char_traits_eq_118(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_length_115(mut chars: Ptr<i8>) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while (((elem!(chars, n).read()) as i32) != (0_i8 as i32)) {
        n.prefix_inc();
    }
    return n;
}
pub fn char_traits_copy_84(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) -> Ptr<i8> {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < n) {
            'for_body: {
                elem!(to, i).write((elem!(from, i).read()));
            }
            i.prefix_inc();
        }
    }
    return to;
}
pub fn char_traits_eof_81() -> i32 {
    return (-1_i32 as i32);
}
pub fn char_traits_to_int_type_83(c: LvalueRef<Const<i8>>) -> i32 {
    let c = c.const_cast();
    {
        return (((c.read()) as u8) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_to_char_type_85(c: LvalueRef<Const<i32>>) -> i8 {
    let c = c.const_cast();
    return ((c.read()) as i8);
}
pub fn char_traits_eq_int_type_82(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (a.read()) } == { (b.read()) });
}
pub fn char_traits_not_eof_125(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.const_cast();
    return if ((c.read()) == (-1_i32 as i32)) {
        0
    } else {
        (c.read())
    };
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
        ({ Self::operator_deref(LvalueRef::bind((a).clone())) })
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
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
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
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl Destructible for std_basic_iostream_char__std_char_traits_char__ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_basic_iostream_char__std_char_traits_char__::destroy is never defined")
    }
}
impl MoveAssignable for std_basic_iostream_char__std_char_traits_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_char__std_char_traits_char__::move_assign is never defined"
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
pub fn __cpp2rust_init_globals() {
    let _ = none_2.with(|_| ());
    let _ = ctype_3.with(|_| ());
    let _ = numeric_4.with(|_| ());
    let _ = collate_5.with(|_| ());
    let _ = time_6.with(|_| ());
    let _ = monetary_7.with(|_| ());
    let _ = messages_8.with(|_| ());
    let _ = all_9.with(|_| ());
    let _ = boolalpha_48.with(|_| ());
    let _ = dec_49.with(|_| ());
    let _ = fixed_50.with(|_| ());
    let _ = hex_51.with(|_| ());
    let _ = internal_52.with(|_| ());
    let _ = left_53.with(|_| ());
    let _ = oct_54.with(|_| ());
    let _ = right_55.with(|_| ());
    let _ = scientific_56.with(|_| ());
    let _ = showbase_57.with(|_| ());
    let _ = showpoint_58.with(|_| ());
    let _ = showpos_59.with(|_| ());
    let _ = skipws_60.with(|_| ());
    let _ = unitbuf_61.with(|_| ());
    let _ = uppercase_62.with(|_| ());
    let _ = adjustfield_63.with(|_| ());
    let _ = basefield_64.with(|_| ());
    let _ = floatfield_65.with(|_| ());
    let _ = badbit_66.with(|_| ());
    let _ = eofbit_67.with(|_| ());
    let _ = failbit_68.with(|_| ());
    let _ = goodbit_69.with(|_| ());
    let _ = app_70.with(|_| ());
    let _ = ate_71.with(|_| ());
    let _ = binary_72.with(|_| ());
    let _ = in_73.with(|_| ());
    let _ = out_74.with(|_| ());
    let _ = trunc_75.with(|_| ());
    let _ = beg_76.with(|_| ());
    let _ = cur_77.with(|_| ());
    let _ = end_78.with(|_| ());
    let _ = upper_88.with(|_| ());
    let _ = lower_89.with(|_| ());
    let _ = alpha_90.with(|_| ());
    let _ = digit_91.with(|_| ());
    let _ = xdigit_92.with(|_| ());
    let _ = space_93.with(|_| ());
    let _ = print_94.with(|_| ());
    let _ = graph_95.with(|_| ());
    let _ = cntrl_96.with(|_| ());
    let _ = punct_97.with(|_| ());
    let _ = alnum_98.with(|_| ());
    let _ = blank_99.with(|_| ());
    let _ = table_size_100.with(|_| ());
    let _ = id_19.with(|_| ());
    let _ = id_23.with(|_| ());
    let _ = id_21.with(|_| ());
    let _ = id_25.with(|_| ());
    let _ = __cpp2rust_cout_buffer_122.with(|_| ());
    let _ = cout_124.with(|_| ());
}
