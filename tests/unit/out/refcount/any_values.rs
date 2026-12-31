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
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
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
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___any_construct {}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___any_value {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___any_value_VTable>,
}
pub struct std___any_value_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<std___any_value>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___any_value>),
    pub __destroy: fn(Ptr<std___any_value>),
    pub clone: fn(LvalueRef<Const<std___any_value>>) -> Ptr<std___any_value>,
    pub type_: fn(LvalueRef<Const<std___any_value>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___any_value {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_value>(c"St11__any_value"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_value>>) -> Ptr<std___any_value> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_value>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___any_value {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___any_value>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___any_value {
    fn delete_virtual(__p: Ptr<std___any_value>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_value {
    fn destroy_virtual(this: LvalueRef<std___any_value>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_value {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_value>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
}
impl Destructible for std___any_value {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
impl std___any_holder_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: std___any_construct, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        field!(this, value).write((args.read()));
    }
}
impl std___any_holder_int_ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<i32>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___any_holder_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    pub value: i32,
}
impl std___any_holder_int_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_int_>(c"St12__any_holderIiE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___any_holder_int_>(offset_of_field!(
                std___any_holder_int_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_int_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___any_holder_int_>(offset_of_field!(
                std___any_holder_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___any_holder_int_>(offset_of_field!(
                std___any_holder_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| {
            std___any_holder_int_::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_int_>(offset_of_field!(
                    std___any_holder_int_,
                    __base
                )),
            ))
        },
        type_: |__this| {
            std___any_holder_int_::type_(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_int_>(offset_of_field!(
                    std___any_holder_int_,
                    __base
                )),
            ))
        },
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_holder_int_>>) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_int_ {
    fn upcast(__p: Ptr<std___any_holder_int_>) -> Ptr<std___any_value> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___any_holder_int_> for std___any_value {
    fn downcast(__p: Ptr<std___any_value>) -> Ptr<std___any_holder_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___any_holder_int_>(offset_of_field!(
                std___any_holder_int_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___any_holder_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___any_holder_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___any_holder_int_ {
    fn delete_virtual(__p: Ptr<std___any_holder_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_int_ {
    fn destroy_virtual(this: LvalueRef<std___any_holder_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_int_ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(<std___any_holder_int_ as ZeroInitialization>::zero_init());
            std___any_holder_int_::constructor_1_2(
                __p.clone(),
                <std___any_construct>::default(),
                LvalueRef::bind(field_ptr!(this, value)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_int_>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        field!(this, value).write(_a0.with(|__s| __s.value));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_int_>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_int_::__VTABLE_0));
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: RvalueRef<Vec<i8>>,
    ) {
        let args = args.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        field!(this, value).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<Vec<i8>>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >(c"St12__any_holderINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new(__p.clone())); }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| {
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))), )
        },
        type_: |__this| {
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))), )
        },
    };
    pub fn clone_virtual(
        this: LvalueRef<Const<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
    ) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___any_value>
    for std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr<
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) -> Ptr<std___any_value> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for std___any_value
{
    fn downcast(
        __p: Ptr<std___any_value>,
    ) -> Ptr<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)))
    }
}
impl Polymorphic
    for std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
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
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn delete_virtual(
        __p: Ptr<
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn destroy_virtual(
        this: LvalueRef<
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p.clone(), <std___any_construct >::default() , LvalueRef::bind(field_ref!(this , value).as_pointer() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                type_info_of_0(Ptr::<i8>::from_string_literal(
                    b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
                ))
            })
            .const_cast(),
        );
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        field!(this, value).write(((*_a0.upgrade().deref()).value).clone());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___any_holder_char_ {
    pub fn constructor_1_1(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<i8>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_char_::__VTABLE_0));
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___any_holder_char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    pub value: i8,
}
impl std___any_holder_char_ {
    const __VTABLE_0: std___any_value_VTable = std___any_value_VTable {
        __type: TypeInfo::of::<std___any_holder_char_>(c"St12__any_holderIcE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___any_holder_char_>(offset_of_field!(
                std___any_holder_char_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_holder_char_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___any_value>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___any_holder_char_>(offset_of_field!(
                std___any_holder_char_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___any_holder_char_>(offset_of_field!(
                std___any_holder_char_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this| {
            std___any_holder_char_::clone(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_char_>(offset_of_field!(
                    std___any_holder_char_,
                    __base
                )),
            ))
        },
        type_: |__this| {
            std___any_holder_char_::type_(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___any_holder_char_>(offset_of_field!(
                    std___any_holder_char_,
                    __base
                )),
            ))
        },
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_holder_char_>>) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_char_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_char_ {
    fn upcast(__p: Ptr<std___any_holder_char_>) -> Ptr<std___any_value> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___any_holder_char_> for std___any_value {
    fn downcast(__p: Ptr<std___any_value>) -> Ptr<std___any_holder_char_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___any_holder_char_>(offset_of_field!(
                std___any_holder_char_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___any_holder_char_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___any_holder_char_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___any_holder_char_ {
    fn delete_virtual(__p: Ptr<std___any_holder_char_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_char_ {
    fn destroy_virtual(this: LvalueRef<std___any_holder_char_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_char_ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(<std___any_holder_char_ as ZeroInitialization>::zero_init());
            std___any_holder_char_::constructor_1_1(
                __p.clone(),
                <std___any_construct>::default(),
                LvalueRef::bind(field_ptr!(this, value)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"c")) }).const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_char_>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_char_::__VTABLE_0));
        field!(this, value).write(_a0.with(|__s| __s.value));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_char_>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___any_holder_char_::__VTABLE_0));
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
impl std___any_holder_double_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: std___any_construct, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        field!(this, value).write((args.read()));
    }
}
impl std___any_holder_double_ {
    pub fn constructor_1_2(
        this: Ptr<Self>,
        mut _a0: std___any_construct,
        args: LvalueRef<Const<f64>>,
    ) {
        let args = args.const_cast();
        std___any_value::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___any_holder_double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___any_value,
    #[offset(8)]
    pub value: f64,
}
impl std___any_holder_double_ {
    const __VTABLE_0: std___any_value_VTable =
        std___any_value_VTable {
            __type: TypeInfo::of::<std___any_holder_double_>(c"St12__any_holderIdE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___any_holder_double_>(offset_of_field!(
                    std___any_holder_double_,
                    __base
                ));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___any_holder_double_>() {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___any_value>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___any_holder_double_>(offset_of_field!(
                    std___any_holder_double_,
                    __base
                ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___any_holder_double_>(offset_of_field!(
                    std___any_holder_double_,
                    __base
                ));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            clone: |__this| {
                std___any_holder_double_::clone(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___any_holder_double_>(
                        offset_of_field!(std___any_holder_double_, __base),
                    ),
                ))
            },
            type_: |__this| {
                std___any_holder_double_::type_(LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___any_holder_double_>(
                        offset_of_field!(std___any_holder_double_, __base),
                    ),
                ))
            },
        };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_holder_double_>>) -> Ptr<std___any_value> {
        std___any_value::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_holder_double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___any_value::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___any_value> for std___any_holder_double_ {
    fn upcast(__p: Ptr<std___any_holder_double_>) -> Ptr<std___any_value> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___any_holder_double_> for std___any_value {
    fn downcast(__p: Ptr<std___any_value>) -> Ptr<std___any_holder_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___any_holder_double_>(offset_of_field!(
                std___any_holder_double_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___any_holder_double_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___any_holder_double_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___any_holder_double_ {
    fn delete_virtual(__p: Ptr<std___any_holder_double_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___any_holder_double_ {
    fn destroy_virtual(this: LvalueRef<std___any_holder_double_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___any_holder_double_ {
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___any_value> {
        let this = this.const_cast();
        return ({
            let __p = Ptr::alloc(<std___any_holder_double_ as ZeroInitialization>::zero_init());
            std___any_holder_double_::constructor_1_2(
                __p.clone(),
                <std___any_construct>::default(),
                LvalueRef::bind(field_ptr!(this, value)),
            );
            __p
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"d")) }).const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_holder_double_>>) {
        let _a0 = _a0.const_cast();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        field!(this, value).write(_a0.with(|__s| __s.value));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___any_holder_double_>) {
        let _a0 = _a0.as_pointer();
        std___any_value::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___any_holder_double_::__VTABLE_0));
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
    }
}
impl std_any {
    pub fn constructor_4_1(this: Ptr<Self>, value: RvalueRef<i32>) {
        let value = value.as_pointer();
        field!(this, value_).write(
            ({
                let __p = Ptr::alloc(<std___any_holder_int_ as ZeroInitialization>::zero_init());
                std___any_holder_int_::constructor_1_1(
                    __p.clone(),
                    <std___any_construct>::default(),
                    RvalueRef::bind((value).clone()),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
    }
}
impl std_any {
    pub fn constructor_4_2(this: Ptr<Self>, value: RvalueRef<Vec<i8>>) {
        let value = value.as_pointer();
        field!(this, value_).write(({ let __p = Ptr::alloc(<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p.clone(), <std___any_construct >::default() , RvalueRef::bind((value ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) );
    }
}
impl std_any {
    pub fn constructor_4_3(this: Ptr<Self>, value: RvalueRef<f64>) {
        let value = value.as_pointer();
        field!(this, value_).write(
            ({
                let __p = Ptr::alloc(<std___any_holder_double_ as ZeroInitialization>::zero_init());
                std___any_holder_double_::constructor_1_1(
                    __p.clone(),
                    <std___any_construct>::default(),
                    RvalueRef::bind((value).clone()),
                );
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_any {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<std___any_value>,
}
impl std_any {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_any>>) {
        let other = other.const_cast();
        field!(this, value_).write(if (other.with(|__s| __s.value_.clone())).is_null() {
            Ptr::<std___any_value>::null()
        } else {
            ({
                std___any_value::clone_virtual(LvalueRef::bind(
                    other.with(|__s| __s.value_.clone()),
                ))
            })
        });
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_any>) {
        let other = other.as_pointer();
        field!(this, value_).write(other.with(|__s| __s.value_.clone()));
        field!(other, value_).write(Ptr::<std___any_value>::null());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
        field!(this, value_).write(Ptr::<std___any_value>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_any>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut value: Ptr<std___any_value> = this.with(|__s| __s.value_.clone());
        field!(this, value_).write(other.with(|__s| __s.value_.clone()));
        field!(other, value_).write((value).clone());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.value_.clone())).is_null());
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(if (this.with(|__s| __s.value_.clone())).is_null() {
            (({ type_info_of_0(Ptr::<i8>::from_string_literal(b"v")) }).const_cast())
        } else {
            (({
                std___any_value::type__virtual(LvalueRef::bind(this.with(|__s| __s.value_.clone())))
            })
            .const_cast())
        });
    }
    pub fn operator_assign_10_double_void(
        this: LvalueRef<Self>,
        value: RvalueRef<f64>,
    ) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        object!(
            copy,
            std_any::constructor_4_3(RvalueRef::bind((value).clone()))
        );
        ({
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(copy.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn __get_17_int(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        let mut holder: Ptr<std___any_holder_int_> = {
            let __p = this.with(|__s| __s.value_.clone());
            if __p.is_null() {
                Ptr::<std___any_holder_int_>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(
                    __p.clone(),
                    ::std::any::TypeId::of::<std___any_holder_int_>(),
                )
                .map_or(Ptr::<std___any_holder_int_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
            }
        };
        return if (holder).is_null() {
            Ptr::<i32>::null()
        } else {
            (field_ptr!(holder, value))
        };
    }
    pub fn __get_17_char(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        let mut holder: Ptr<std___any_holder_char_> = {
            let __p = this.with(|__s| __s.value_.clone());
            if __p.is_null() {
                Ptr::<std___any_holder_char_>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(
                    __p.clone(),
                    ::std::any::TypeId::of::<std___any_holder_char_>(),
                )
                .map_or(Ptr::<std___any_holder_char_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
            }
        };
        return if (holder).is_null() {
            Ptr::<i8>::null()
        } else {
            (field_ptr!(holder, value))
        };
    }
    pub fn __get_17_class_std_basic_string_char_(this: LvalueRef<Const<Self>>) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        let mut holder: Ptr<
            std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        > = {
            let __p = this.with(|__s| __s.value_.clone());
            if __p.is_null() {
                Ptr::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(__p.clone(), ::std::any::TypeId::of::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>()).map_or(Ptr::<std___any_holder_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null(), |__r| *__r.downcast().unwrap())
            }
        };
        return if (holder).is_null() {
            Ptr::<Vec<i8>>::null()
        } else {
            (field_ref!(holder, value).as_pointer())
        };
    }
    pub fn __get_17_double(this: LvalueRef<Const<Self>>) -> Ptr<f64> {
        let this = this.const_cast();
        let mut holder: Ptr<std___any_holder_double_> = {
            let __p = this.with(|__s| __s.value_.clone());
            if __p.is_null() {
                Ptr::<std___any_holder_double_>::null()
            } else {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__cast;
                __f(
                    __p.clone(),
                    ::std::any::TypeId::of::<std___any_holder_double_>(),
                )
                .map_or(Ptr::<std___any_holder_double_>::null(), |__r| {
                    *__r.downcast().unwrap()
                })
            }
        };
        return if (holder).is_null() {
            Ptr::<f64>::null()
        } else {
            (field_ptr!(holder, value))
        };
    }
}
impl Destructible for std_any {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_any::reset(LvalueRef::bind(this.clone())) });
    }
}
impl CopyAssignable for std_any {
    fn copy_assign(this: LvalueRef<Self>, other: LvalueRef<Const<std_any>>) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let other = other.const_cast();
        object!(
            copy,
            std_any::constructor_2(LvalueRef::bind((other).clone()))
        );
        ({
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(copy.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_any {
    fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_any>) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(
            moved,
            std_any::constructor_3(RvalueRef::bind((other).clone()))
        );
        ({
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(moved.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_any {
    fn default() -> Self {
        {
            std_any {
                value_: Ptr::<std___any_value>::null(),
            }
        }
    }
}
pub fn any_cast_1(mut any: Ptr<std_any>) -> Ptr<i8> {
    return if (any).is_null() {
        Ptr::<i8>::null()
    } else {
        ({ std_any::__get_17_char(LvalueRef::bind((any).clone())) })
    };
}
pub fn any_cast_2(mut any: Ptr<std_any>) -> Ptr<i32> {
    return if (any).is_null() {
        Ptr::<i32>::null()
    } else {
        ({ std_any::__get_17_int(LvalueRef::bind((any).clone())) })
    };
}
pub fn any_cast_3(mut any: Ptr<std_any>) -> Ptr<Vec<i8>> {
    return if (any).is_null() {
        Ptr::<Vec<i8>>::null()
    } else {
        ({ std_any::__get_17_class_std_basic_string_char_(LvalueRef::bind((any).clone())) })
    };
}
pub fn any_cast_4(mut any: Ptr<std_any>) -> Ptr<f64> {
    return if (any).is_null() {
        Ptr::<f64>::null()
    } else {
        ({ std_any::__get_17_double(LvalueRef::bind((any).clone())) })
    };
}
pub fn any_cast_5(any: LvalueRef<std_any>) -> i32 {
    let any = any.as_pointer();
    let mut value: Ptr<i32> = ({ any_cast_2((any).clone()) });
    if (value).is_null() {
        std::process::abort();
    }
    return ((value.read()) as i32);
}
pub fn any_cast_6(any: LvalueRef<std_any>) -> LvalueRef<Vec<i8>> {
    let any = any.as_pointer();
    let mut value: Ptr<Vec<i8>> = ({ any_cast_3((any).clone()) });
    if (value).is_null() {
        std::process::abort();
    }
    return LvalueRef::bind(value);
}
pub fn any_cast_7(any: LvalueRef<std_any>) -> LvalueRef<Const<f64>> {
    let any = any.as_pointer();
    let mut value: Ptr<f64> = ({ any_cast_4((any).clone()) });
    if (value).is_null() {
        std::process::abort();
    }
    return LvalueRef::bind(value);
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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(x, (std_any), |x| {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_any::constructor_4_1(
            x.clone(),
            RvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(3)))),
        )
    });
    object!(y, (std_any), |y| {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_any::constructor_4_2(
            y.clone(),
            RvalueRef::bind(temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"s")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
        )
    });
    printf!(
        b"%d %d\n",
        (({ std_any::has_value(LvalueRef::bind(x.as_pointer()),) }) as i32),
        ({ any_cast_5(LvalueRef::bind(x.as_pointer()),) })
    );
    printf!(
        b"%d\n",
        ((({ any_cast_1((x.as_pointer()),) }).is_null()) as i32)
    );
    object!(z, std_any::constructor_2(LvalueRef::bind(y.as_pointer())));
    assign!(x = z);
    {
        temporary!(__tmp_2: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_2 = Rc::new(RefCell::new(2.5_f64)));
            std_any::operator_assign_10_double_void(
                LvalueRef::bind(x.as_pointer()),
                RvalueRef::bind(__tmp_2.as_pointer()),
            )
        })
    };
    printf!(
        b"%s %g\n",
        (({ any_cast_6(LvalueRef::bind(y.as_pointer()),) })
            .as_pointer()
            .decay()),
        (({ any_cast_7(LvalueRef::bind(x.as_pointer()),) })
            .const_cast()
            .read())
    );
    ({ std_any::reset(LvalueRef::bind(x.as_pointer())) });
    ({
        std_any::swap(
            LvalueRef::bind(y.as_pointer()),
            LvalueRef::bind(x.as_pointer()),
        )
    });
    printf!(
        b"%d %d\n",
        (({ std_any::has_value(LvalueRef::bind(x.as_pointer()),) }) as i32),
        (({ std_any::has_value(LvalueRef::bind(y.as_pointer()),) }) as i32)
    );
    0
}
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_8> = (*first_9.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if ({
                    let mut __it1 =
                        ({ std_type_info::name(LvalueRef::bind(field_ptr!(node, info))) })
                            .to_c_string_iterator();
                    let mut __it2 = (name).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0)
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = node.with(|__s| __s.next.clone());
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_8 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_9.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_9.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_9.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_8 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_8>,
}
libcc2rs::shared_static!(
    static first_9: Value<Ptr<Node_8>> = Rc::new(RefCell::new(Ptr::<Node_8>::null()));
);
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
