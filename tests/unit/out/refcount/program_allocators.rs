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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_bad_alloc {
    fn upcast(__p: Ptr<std_bad_alloc>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_bad_alloc> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_bad_alloc> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_bad_alloc>(offset_of_field!(std_bad_alloc, __base))
        })
    }
}
impl Polymorphic for std_bad_alloc {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_bad_alloc>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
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
pub struct std_default_delete_Pool_Noisy__Slotarrarr_ {}
impl std_default_delete_Pool_Noisy__Slotarrarr_ {
    pub fn operator_call_3_union_Pool_struct_Noisy__Slot(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<Pool_Noisy__Slot>,
    ) {
        let this = this.const_cast();
        const _: () = assert!((40usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                for __i in (0..__p.len()).rev() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
                }
                __p.delete();
            }
        };
    }
}
impl std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Pool_Noisy__Slot>,
        _a1: LvalueRef<std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_ >,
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
pub struct std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Pool_Noisy__Slot>,
}
impl std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Pool_Noisy__Slot>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Pool_Noisy__Slot>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Pool_Noisy__Slotarrarr_> = Rc::new(RefCell::new(
            <std_default_delete_Pool_Noisy__Slotarrarr_>::default(),
        ));
        std_default_delete_Pool_Noisy__Slotarrarr_::operator_call_3_union_Pool_struct_Noisy__Slot(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        mut p: Ptr<Noisy>,
        deleter: RvalueRef<Pool_Noisy__Del>,
    ) {
        let deleter = deleter.as_pointer();
        field!(this, pointer_).write((p).clone());
        field!(this, deleter_).write((*deleter.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Noisy>,
    #[offset(8)]
    #[byte_size(8)]
    pub deleter_: Pool_Noisy__Del,
}
impl std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_ {
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Noisy>) {
        let this = this.as_pointer();
        Pool_Noisy__Del::operator_call(LvalueRef::bind(field_ptr!(this, deleter_)), (p).clone());
    }
}
impl std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Pool_Noisy__Slot>) {
        std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_ , }
impl std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<
            std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__,
        >,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_::constructor_4_1(field_ptr!(this, data_), ( { std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
    }
    pub fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Pool_Noisy__Slot> {
        let this = this.const_cast();
        return LvalueRef::bind(
            this.with(|__s| __s.data_.pointer_.clone())
                .offset((i) as isize),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Pool_Noisy__Slot> {
        let this = this.as_pointer();
        let mut p: Ptr<Pool_Noisy__Slot> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Pool_Noisy__Slot>::null());
        return p;
    }
}
impl Destructible
    for std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Pool_Noisy__Slot_ptr__std_default_delete_Pool_Noisy__Slotarrarr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Pool_Noisy__Slot>::null());
    }
}
impl std_unique_ptr_Noisy__Pool_Noisy__Del_ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        mut p: Ptr<Noisy>,
        deleter: RvalueRef<Pool_Noisy__Del>,
    ) {
        let deleter = deleter.as_pointer();
        std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_::constructor_3_1(
            field_ptr!(this, data_),
            (p).clone(),
            RvalueRef::bind((deleter).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_ptr_Noisy__Pool_Noisy__Del_ {
    #[offset(0)]
    #[byte_size(16)]
    data_: std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_,
}
impl std_unique_ptr_Noisy__Pool_Noisy__Del_ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Noisy> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
}
impl Destructible for std_unique_ptr_Noisy__Pool_Noisy__Del_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Noisy_ptr__Pool_Noisy__Del__false_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Noisy>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<
        std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__,
    >,
    mut size: usize,
) {
    std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__::constructor_3_1(__return.clone(), { let __n = (size ) as usize; let __p = Ptr::alloc_array((0..__n).map(|_| <Pool_Noisy__Slot as ZeroInitialization>::zero_init()).collect::<Box<[Pool_Noisy__Slot]>>()); for __i in 0..__n { Pool_Noisy__Slot::constructor_1(__p.offset(__i)) ;
} __p } ) ;
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
struct Arena_Block {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<Arena_Block>,
    #[offset(8)]
    pub used: usize,
    #[offset(16)]
    pub cap: usize,
    #[offset(32)]
    #[byte_size(1)]
    #[array_len(1)]
    pub data: Box<[u8]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
struct Arena_Fin {
    #[offset(0)]
    #[byte_size(8)]
    pub f: FnPtr<fn(AnyPtr)>,
    #[offset(8)]
    #[byte_size(8)]
    pub p: AnyPtr,
    #[offset(16)]
    #[byte_size(8)]
    pub next: Ptr<Arena_Fin>,
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Arena {
    #[offset(0)]
    #[byte_size(8)]
    h_: Ptr<Arena_Block>,
    #[offset(8)]
    #[byte_size(8)]
    fin_: Ptr<Arena_Fin>,
}
impl Arena {
    fn raw_(this: LvalueRef<Self>, mut n: usize, mut al: usize) -> AnyPtr {
        let this = this.as_pointer();
        if !(this.with(|__s| __s.h_.clone())).is_null() {
            let mut o: usize = ({
                (((this.with(|__s| __s.h_.clone()).with(|__s| __s.used)).wrapping_add(al))
                    .wrapping_sub(1_usize))
            } & { !((al).wrapping_sub(1_usize)) });
            if ({ (o).wrapping_add(n) } <= { this.with(|__s| __s.h_.clone()).with(|__s| __s.cap) })
            {
                field!(this.with(|__s| __s.h_.clone()), used).write((o).wrapping_add(n));
                return (array_field_ptr!(this.with(|__s| __s.h_.clone()), data)
                    .offset((o) as isize))
                .to_any();
            }
        }
        let mut cap: usize = ((libcc2rs::max(((n).wrapping_add(al) as u64), (256_u64))) as usize);
        let mut b: Ptr<Arena_Block> =
            libcc2rs::c_malloc(((48usize as u64).wrapping_add((cap as u64)) as usize))
                .reinterpret_cast::<Arena_Block>();
        if !(!(b).is_null()) {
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
        field!(b, next).write(this.with(|__s| __s.h_.clone()));
        field!(b, used).write(0_usize);
        field!(b, cap).write(cap);
        field!(this, h_).write((b).clone());
        return ({ Arena::raw_(LvalueRef::bind(this.clone()), n, al) });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_5_struct_Noisy_int_const_char__ref_arr4arr(
        this: LvalueRef<Self>,
        a_0: RvalueRef<i32>,
        a_1: Ptr<i8>,
    ) -> Ptr<Noisy> {
        let this = this.as_pointer();
        let a_0 = a_0.as_pointer();
        let mut p: Ptr<Noisy> = {
            let __p = ({ Arena::raw_(LvalueRef::bind(this.clone()), 40usize, 8usize) })
                .reinterpret_cast::<Noisy>();
            {
                temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                Noisy::constructor_1(
                    __p.clone(),
                    (a_0.read()),
                    ParameterObject::bind(temporary!(
                        __tmp_0 = Rc::new(RefCell::new({
                            let mut __bytes = (a_1).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
            __p
        };
        {
            let __rhs = {
                let __p = ({ Arena::raw_(LvalueRef::bind(this.clone()), 24usize, 8usize) })
                    .reinterpret_cast::<Arena_Fin>();
                (__p.clone()).write(Arena_Fin {
                    f: FnPtr::<fn(AnyPtr)>::new(|mut q: AnyPtr| {
                        ({
                            <Noisy as Destructible>::destroy(LvalueRef::bind(
                                q.reinterpret_cast::<Noisy>(),
                            ))
                        });
                    }),
                    p: (p).to_any(),
                    next: this.with(|__s| __s.fin_.clone()),
                });
                __p
            };
            field!(this, fin_).write(__rhs);
        }
        return p;
    }
    pub fn make_5_struct_std_array_int__60_(this: LvalueRef<Self>) -> Ptr<Box<[i32]>> {
        let this = this.as_pointer();
        let mut p: Ptr<Box<[i32]>> = {
            let __p = ({ Arena::raw_(LvalueRef::bind(this.clone()), 240usize, 4usize) })
                .reinterpret_cast::<i32>()
                .to_array(60);
            (__p.clone()).write(Box::<[i32]>::from(std::array::from_fn::<_, 60, _>(|_| {
                0_i32
            })));
            __p
        };
        {}
        return p;
    }
    pub fn make_5_double_double(this: LvalueRef<Self>, a: RvalueRef<f64>) -> Ptr<f64> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        let mut p: Ptr<f64> = {
            let __p = ({
                Arena::raw_(
                    LvalueRef::bind(this.clone()),
                    ::std::mem::size_of::<f64>(),
                    ::std::mem::align_of::<f64>(),
                )
            })
            .reinterpret_cast::<f64>();
            (__p.clone()).write((a.read()));
            __p
        };
        {}
        return p;
    }
}
impl Destructible for Arena {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while !(this.with(|__s| __s.fin_.clone())).is_null() {
            'for_body: {
                ({
                    this.with(|__s| __s.fin_.clone())
                        .with(|__s| __s.f.clone())
                        .call(this.with(|__s| __s.fin_.clone()).with(|__s| __s.p.clone()))
                });
            }
            field!(this, fin_).write(
                this.with(|__s| __s.fin_.clone())
                    .with(|__s| __s.next.clone()),
            );
        }
        'loop_: while !(this.with(|__s| __s.h_.clone())).is_null() {
            libcc2rs::c_free(
                (({
                    exchange_1(
                        LvalueRef::bind(field_ptr!(this, h_)),
                        LvalueRef::bind(field_ptr!(this.with(|__s| __s.h_.clone()), next)),
                    )
                })
                .to_any()),
            );
        }
    }
}
impl Default for Arena {
    fn default() -> Self {
        {
            Arena {
                h_: Ptr::<Arena_Block>::null(),
                fin_: Ptr::<Arena_Fin>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct Noisy {
    #[offset(0)]
    pub id: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl Noisy {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        field!(this, id).write(i);
        field!(this, s).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl Destructible for Noisy {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('~' as i8)));
                    };
                    {
                        let mut __tmp_1 = { this.with(|__s| __s.id) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*this.upgrade().deref()).s)))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct Pool_Noisy__Slot {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(40)]
    pub v: Noisy,
}
impl Pool_Noisy__Slot {
    pub fn v(this: Ptr<Self>) -> Ptr<Noisy> {
        field_ptr!(this, v)
    }
    pub fn next(this: Ptr<Self>) -> Ptr<Ptr<Pool_Noisy__Slot>> {
        this.reinterpret_cast()
    }
}
impl Pool_Noisy__Slot {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({
            let __u: Value<Pool_Noisy__Slot> = Rc::new(RefCell::new(
                <Pool_Noisy__Slot as ZeroInitialization>::zero_init(),
            ));
            Pool_Noisy__Slot::next(__u.as_pointer()).write(Ptr::<Pool_Noisy__Slot>::null());
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl Destructible for Pool_Noisy__Slot {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Pool_Noisy__Del {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<Pool_Noisy_>,
}
impl Pool_Noisy__Del {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut t: Ptr<Noisy>) {
        let this = this.const_cast();
        ({ <Noisy as Destructible>::destroy(LvalueRef::bind((t).clone())) });
        let mut s: Ptr<Pool_Noisy__Slot> = t.reinterpret_cast::<Pool_Noisy__Slot>();
        Pool_Noisy__Slot::next(s.clone())
            .write(this.with(|__s| __s.p.clone()).with(|__s| __s.free_.clone()));
        field!(this.with(|__s| __s.p.clone()), free_).write((s).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct Pool_Noisy_ {
    #[offset(0)]
    #[byte_size(24)]
    chunks_: CxxVector<
        std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__,
    >,
    #[offset(24)]
    #[byte_size(8)]
    free_: Ptr<Pool_Noisy__Slot>,
}
impl Pool_Noisy_ {
    pub fn chunks(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((*this.upgrade().deref()).chunks_).size();
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Pool_Noisy_>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            (field_ptr!(this, chunks_)),
            ((field_ptr!(_a0, chunks_)).bind_rvalue(),),
        );
        field!(this, free_).write({ (*_a0.upgrade().deref()).free_.clone() });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, chunks_)), ());
        field!(this, free_).write(Ptr::<Pool_Noisy__Slot>::null());
    }
    pub fn get_1_int_const_char__ref_arr2arr(
        this: LvalueRef<Self>,
        __return: Ptr<std_unique_ptr_Noisy__Pool_Noisy__Del_>,
        a_0: RvalueRef<i32>,
        a_1: Ptr<i8>,
    ) {
        let this = this.as_pointer();
        let a_0 = a_0.as_pointer();
        if !(!(this.with(|__s| __s.free_.clone())).is_null()) {
            {
                temporary!(__tmp_2: Value<std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::push_back(
                    (field_ptr!(this, chunks_)).bind_lvalue(),
                    (temporary!(__tmp_2, ({ make_unique_0(__tmp_2.as_pointer(), 4_usize,) })))
                        .bind_rvalue(),
                )
            };
            {
                let mut i: i32 = 0;
                'loop_: while (i < 4) {
                    'for_body: {
                        let s : Ptr< Pool_Noisy__Slot > = (( { std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__ :: operator_index ( LvalueRef::bind(({ ((*this .upgrade().deref()) . chunks_ ).back() }) ) , ( i as usize ) , ) } ) ).as_pointer() ;
                        Pool_Noisy__Slot::next(s.clone()).write(this.with(|__s| __s.free_.clone()));
                        field!(this, free_).write((s).clone());
                    }
                    i.prefix_inc();
                }
            }
        }
        let mut s: Ptr<Pool_Noisy__Slot> = this.with(|__s| __s.free_.clone());
        field!(this, free_).write((Pool_Noisy__Slot::next(s.clone()).read()));
        {
            temporary!(__tmp_4: Value<Pool_Noisy__Del > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unique_ptr_Noisy__Pool_Noisy__Del_::constructor_5_1(
                __return.clone(),
                {
                    let __p =
                        ((Pool_Noisy__Slot::v(s.clone())).to_any()).reinterpret_cast::<Noisy>();
                    {
                        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        Noisy::constructor_1(
                            __p.clone(),
                            (a_0.read()),
                            ParameterObject::bind(temporary!(
                                __tmp_3 = Rc::new(RefCell::new({
                                    let mut __bytes = (a_1).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                        )
                    };
                    __p
                },
                RvalueRef::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new(Pool_Noisy__Del { p: (this).clone() }))
                )),
            )
        };
        return;
    }
}
impl Any {
    pub fn constructor_2_1(this: Ptr<Self>, v: RvalueRef<i32>) {
        let v = v.as_pointer();
        field!(this, buf_).write((0..32).map(|_| Default::default()).collect::<Box<[u8]>>());
        field!(this, p_).write(Ptr::<Any_Base>::null());
        {
            let __rhs = ({
                let __p =
                    ((array_field_ptr!(this, buf_)).to_any()).reinterpret_cast::<Any_Model_int_>();
                Any_Model_int_::constructor_1(__p.clone(), (v.read()));
                __p
            })
            .map_non_null(|__p| field_ptr!(__p, __base));
            field!(this, p_).write(__rhs);
        }
    }
}
impl Any {
    pub fn constructor_2_2(this: Ptr<Self>, v: RvalueRef<Vec<i8>>) {
        let v = v.as_pointer();
        field!(this, buf_).write((0..32).map(|_| Default::default()).collect::<Box<[u8]>>());
        field!(this, p_).write(Ptr::<Any_Base>::null());
        {
            let __rhs = ({ let __p = Ptr::alloc(<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); { temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__p.clone(), ParameterObject::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(v.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) )))) ) } ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
            field!(this, p_).write(__rhs);
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
struct Any_Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Any_Base_VTable>,
}
pub struct Any_Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Any_Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Any_Base>),
    pub __destroy: fn(Ptr<Any_Base>),
    pub clone: fn(LvalueRef<Const<Any_Base>>, AnyPtr) -> Ptr<Any_Base>,
    pub type_: fn(LvalueRef<Const<Any_Base>>) -> LvalueRef<Const<std_type_info>>,
}
impl Any_Base {
    const __VTABLE_0: Any_Base_VTable = Any_Base_VTable {
        __type: TypeInfo::of::<Any_Base>(c"N3Any4BaseE"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Any_Base>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this, __a0| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub fn clone_virtual(this: LvalueRef<Const<Any_Base>>, __a0: AnyPtr) -> Ptr<Any_Base> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this, __a0)
    }
    pub fn type__virtual(this: LvalueRef<Const<Any_Base>>) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for Any_Base {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Any_Base>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Any_Base {
    fn delete_virtual(__p: Ptr<Any_Base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Any_Base {
    fn destroy_virtual(this: LvalueRef<Any_Base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Any_Base {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Any_Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Any_Base::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Any_Base::__VTABLE_0));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Any_Model_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Any_Base,
    #[offset(8)]
    pub v: i32,
}
impl Any_Model_int_ {
    const __VTABLE_0: Any_Base_VTable = Any_Base_VTable {
        __type: TypeInfo::of::<Any_Model_int_>(c"N3Any5ModelIiEE"),
        __cast: |__this, __type| {
            let __p =
                (__this).derived_ptr::<Any_Model_int_>(offset_of_field!(Any_Model_int_, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Any_Model_int_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Any_Base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p =
                (__this).derived_ptr::<Any_Model_int_>(offset_of_field!(Any_Model_int_, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p =
                (__this).derived_ptr::<Any_Model_int_>(offset_of_field!(Any_Model_int_, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this, __a0| {
            Any_Model_int_::clone(
                LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<Any_Model_int_>(offset_of_field!(Any_Model_int_, __base)),
                ),
                __a0,
            )
        },
        type_: |__this| {
            Any_Model_int_::type_(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<Any_Model_int_>(offset_of_field!(Any_Model_int_, __base)),
            ))
        },
    };
    pub fn clone_virtual(this: LvalueRef<Const<Any_Model_int_>>, __a0: AnyPtr) -> Ptr<Any_Base> {
        Any_Base::clone_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn type__virtual(
        this: LvalueRef<Const<Any_Model_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        Any_Base::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Any_Base> for Any_Model_int_ {
    fn upcast(__p: Ptr<Any_Model_int_>) -> Ptr<Any_Base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Any_Model_int_> for Any_Base {
    fn downcast(__p: Ptr<Any_Base>) -> Ptr<Any_Model_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<Any_Model_int_>(offset_of_field!(Any_Model_int_, __base))
        })
    }
}
impl Polymorphic for Any_Model_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Any_Model_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Any_Model_int_ {
    fn delete_virtual(__p: Ptr<Any_Model_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Any_Model_int_ {
    fn destroy_virtual(this: LvalueRef<Any_Model_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Any_Model_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        Any_Base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Any_Model_int_::__VTABLE_0));
        field!(this, v).write(v);
    }
    pub fn clone(this: LvalueRef<Const<Self>>, mut b: AnyPtr) -> Ptr<Any_Base> {
        let this = this.const_cast();
        return (if (16usize <= 32_usize) {
            {
                let __p = (b).reinterpret_cast::<Any_Model_int_>();
                Any_Model_int_::constructor_1(__p.clone(), this.with(|__s| __s.v));
                __p
            }
        } else {
            {
                let __p = Ptr::alloc(<Any_Model_int_ as ZeroInitialization>::zero_init());
                Any_Model_int_::constructor_1(__p.clone(), this.with(|__s| __s.v));
                __p
            }
        })
        .map_non_null(|__p| field_ptr!(__p, __base));
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_2(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<Any_Model_int_>>) {
        let _a0 = _a0.const_cast();
        Any_Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Any_Model_int_::__VTABLE_0));
        field!(this, v).write(_a0.with(|__s| __s.v));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Any_Model_int_>) {
        let _a0 = _a0.as_pointer();
        Any_Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Any_Model_int_::__VTABLE_0));
        field!(this, v).write({ (*_a0.upgrade().deref()).v });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Any_Base,
    #[offset(8)]
    #[byte_size(32)]
    pub v: Vec<i8>,
}
impl Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    const __VTABLE_0: Any_Base_VTable = Any_Base_VTable {
        __type: TypeInfo::of::<
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >(c"N3Any5ModelINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Any_Base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        clone: |__this, __a0| {
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))), __a0,)
        },
        type_: |__this| {
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))), )
        },
    };
    pub fn clone_virtual(
        this: LvalueRef<
            Const<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
        >,
        __a0: AnyPtr,
    ) -> Ptr<Any_Base> {
        Any_Base::clone_virtual(
            LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        Any_Base::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Any_Base>
    for Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) -> Ptr<Any_Base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    for Any_Base
{
    fn downcast(
        __p: Ptr<Any_Base>,
    ) -> Ptr<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)))
    }
}
impl Polymorphic for Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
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
impl Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn delete_virtual(
        __p: Ptr<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn destroy_virtual(
        this: LvalueRef<
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>, v: ParameterObject<Vec<i8>>) {
        let v = v.as_pointer();
        Any_Base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        field!(this, v).write(v.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn clone(this: LvalueRef<Const<Self>>, mut b: AnyPtr) -> Ptr<Any_Base> {
        let this = this.const_cast();
        return (if ( 40usize <= 32_usize ) { { let __p = (b ).reinterpret_cast::<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___ >(); { temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__p.clone(), ParameterObject::bind(temporary!(__tmp_6 = Rc::new(RefCell::new((((*this .upgrade().deref()) . v ) ).clone())))) ) } ;
__p } } else { { let __p = Ptr::alloc(<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); { temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__p.clone(), ParameterObject::bind(temporary!(__tmp_7 = Rc::new(RefCell::new((((*this .upgrade().deref()) . v ) ).clone())))) ) } ;
__p } } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                type_info_of_2(Ptr::<i8>::from_string_literal(
                    b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
                ))
            })
            .const_cast(),
        );
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        Any_Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        field!(this, v).write(((*_a0.upgrade().deref()).v).clone());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        Any_Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        field!(this, v).write(field!(_a0, v).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(40)]
pub struct Any {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    buf_: Box<[u8]>,
    #[offset(32)]
    #[byte_size(8)]
    p_: Ptr<Any_Base>,
}
impl Any {
    fn local(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ this.with(|__s| __s.p_.clone()).reinterpret_cast::<u8>() } == {
            array_field_ptr!(this, buf_)
        });
    }
    fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(!(this.with(|__s| __s.p_.clone())).is_null()) {
            return;
        }
        if ({ Any::local(LvalueRef::bind(this.clone())) }) {
        } else {
            {
                let __p = this.with(|__s| __s.p_.clone());
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
        }
        field!(this, p_).write(Ptr::<Any_Base>::null());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<Any>>) {
        let o = o.const_cast();
        field!(this, buf_).write((0..32).map(|_| Default::default()).collect::<Box<[u8]>>());
        field!(this, p_).write(if !(o.with(|__s| __s.p_.clone())).is_null() {
            ({
                Any_Base::clone_virtual(
                    LvalueRef::bind(o.with(|__s| __s.p_.clone())),
                    (array_field_ptr!(this, buf_)).to_any(),
                )
            })
        } else {
            Ptr::<Any_Base>::null()
        });
    }
    pub fn get_8_class_std_basic_string_char_(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return if (!(this.with(|__s| __s.p_.clone())).is_null())
            && ({
                std_type_info::operator_eq(
                    LvalueRef::bind(
                        ({
                            Any_Base::type__virtual(LvalueRef::bind(
                                this.with(|__s| __s.p_.clone()),
                            ))
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({
                            type_info_of_2(Ptr::<i8>::from_string_literal(
                                b"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE",
                            ))
                        })
                        .const_cast(),
                    ),
                )
            }) {
            ( field_ref!((this .with(|__s| __s . p_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(Any_Model_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , v).as_pointer() )
        } else {
            Ptr::<Vec<i8>>::null()
        };
    }
    pub fn get_8_int(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if (!(this.with(|__s| __s.p_.clone())).is_null())
            && ({
                std_type_info::operator_eq(
                    LvalueRef::bind(
                        ({
                            Any_Base::type__virtual(LvalueRef::bind(
                                this.with(|__s| __s.p_.clone()),
                            ))
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({ type_info_of_2(Ptr::<i8>::from_string_literal(b"i")) }).const_cast(),
                    ),
                )
            }) {
            (field_ptr!(
                (this.with(|__s| __s.p_.clone())).map_non_null(|__p| __p
                    .derived_ptr::<Any_Model_int_>(offset_of_field!(Any_Model_int_, __base))),
                v
            ))
        } else {
            Ptr::<i32>::null()
        };
    }
}
impl CopyAssignable for Any {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Any>>) -> LvalueRef<Any> {
        let this = this.as_pointer();
        let o = o.const_cast();
        if (this != (o)) {
            ({ Any::reset(LvalueRef::bind(this.clone())) });
            let __rhs = if !(o.with(|__s| __s.p_.clone())).is_null() {
                ({
                    Any_Base::clone_virtual(
                        LvalueRef::bind(o.with(|__s| __s.p_.clone())),
                        (array_field_ptr!(this, buf_)).to_any(),
                    )
                })
            } else {
                Ptr::<Any_Base>::null()
            };
            field!(this, p_).write(__rhs);
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Any {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ Any::reset(LvalueRef::bind(this.clone())) });
    }
}
impl Default for Any {
    fn default() -> Self {
        {
            Any {
                buf_: (0..32).map(|_| Default::default()).collect::<Box<[u8]>>(),
                p_: Ptr::<Any_Base>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
struct Shared_Noisy___lambda_at_program_allocators_cpp_220_16___C {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    #[byte_size(1)]
    pub d: FnPtr<fn(Ptr<Noisy>)>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ {
    #[offset(0)]
    #[byte_size(8)]
    p_: Ptr<Noisy>,
    #[offset(8)]
    #[byte_size(8)]
    c_: Ptr<Shared_Noisy___lambda_at_program_allocators_cpp_220_16___C>,
}
impl Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Noisy>, d: FnPtr<fn(Ptr<Noisy>)>) {
        let d: Value<FnPtr<fn(Ptr<Noisy>)>> = Rc::new(RefCell::new(d));
        field!(this, p_).write((p).clone());
        field!(this, c_).write(Ptr::alloc(
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16___C {
                n: 1,
                d: (*d.borrow()).copy_from(),
            },
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        o: LvalueRef<Const<Shared_Noisy___lambda_at_program_allocators_cpp_220_16__>>,
    ) {
        let o = o.const_cast();
        field!(this, p_).write(o.with(|__s| __s.p_.clone()));
        field!(this, c_).write(o.with(|__s| __s.c_.clone()));
        field!(this.with(|__s| __s.c_.clone()), n).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        o: RvalueRef<Shared_Noisy___lambda_at_program_allocators_cpp_220_16__>,
    ) {
        let o = o.as_pointer();
        field!(this, p_).write(Ptr::<Noisy>::null());
        field!(this, c_).write(Ptr::<
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16___C,
        >::null());
        swap(
            (field_ptr!(this, p_)).bind_lvalue(),
            (field_ptr!(o, p_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, c_)).bind_lvalue(),
            (field_ptr!(o, c_)).bind_lvalue(),
        );
    }
    pub fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<Shared_Noisy___lambda_at_program_allocators_cpp_220_16__>,
    ) -> LvalueRef<Shared_Noisy___lambda_at_program_allocators_cpp_220_16__> {
        let o = o.as_pointer();
        let this = this.as_pointer();
        swap(
            (field_ptr!(this, p_)).bind_lvalue(),
            (field_ptr!(o, p_)).bind_lvalue(),
        );
        swap(
            (field_ptr!(this, c_)).bind_lvalue(),
            (field_ptr!(o, c_)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Noisy> {
        let this = this.const_cast();
        return this.with(|__s| __s.p_.clone());
    }
    pub fn count(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.c_.clone()).with(|__s| __s.n);
    }
}
impl Destructible for Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (!(this.with(|__s| __s.c_.clone())).is_null())
            && (field!(this.with(|__s| __s.c_.clone()), n).with_mut(|__v| __v.prefix_dec().clone())
                == 0)
        {
            ({
                ({ ((*this.with(|__s| __s.c_.clone()).upgrade().deref()).d).clone() })
                    .call(this.with(|__s| __s.p_.clone()))
            });
            this.with(|__s| __s.c_.clone()).delete();
        }
    }
}
impl CopyAssignable for Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_2(
                LvalueRef::bind(src.const_cast())
            )
        );
        Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl MoveAssignable for Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_3(
                RvalueRef::bind(src.as_pointer())
            )
        );
        Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let a: Value<Arena> = Rc::new(RefCell::new(<Arena>::default()));
        let _dtor_a = DestroyGuard::new(&a);
        let mut n: Ptr<Noisy> = {
            temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_8 = Rc::new(RefCell::new(1)));
                Arena::make_5_struct_Noisy_int_const_char__ref_arr4arr(
                    LvalueRef::bind(a.as_pointer()),
                    RvalueRef::bind(__tmp_8.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"one"),
                )
            })
        };
        let mut arr: Ptr<Box<[i32]>> =
            ({ Arena::make_5_struct_std_array_int__60_(LvalueRef::bind(a.as_pointer())) });
        elem!((arr).decay(), 59_usize).write(5);
        {
            temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_9 = Rc::new(RefCell::new(2)));
                Arena::make_5_struct_Noisy_int_const_char__ref_arr4arr(
                    LvalueRef::bind(a.as_pointer()),
                    RvalueRef::bind(__tmp_9.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"two"),
                )
            })
        };
        let mut d: Ptr<f64> = {
            temporary!(__tmp_10: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_10 = Rc::new(RefCell::new(2.5_f64)));
                Arena::make_5_double_double(
                    LvalueRef::bind(a.as_pointer()),
                    RvalueRef::bind(__tmp_10.as_pointer()),
                )
            })
        };
        {
            {
                {
                    match (
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&(*n.upgrade().deref()).s)))
                            });
                            libcc2rs::cout()
                        },
                        { (elem!((arr).decay(), 59_usize).read()) },
                    ) {
                        (__tmp_11, mut __tmp_12) => {
                            __tmp_11.with_mut(|__v: &mut Stream| __v.put((__tmp_12)));
                        }
                    };
                    {
                        let mut __tmp_13 = { (d.read()) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_13)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put(
                            ((d.to_int() as u64)
                                .wrapping_rem((::std::mem::align_of::<f64>() as u64))),
                        )
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    {
        object!(p, Pool_Noisy_::constructor_1());
        object!(x, (std_unique_ptr_Noisy__Pool_Noisy__Del_), |x| {
            temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_14 = Rc::new(RefCell::new(3)));
                Pool_Noisy_::get_1_int_const_char__ref_arr2arr(
                    LvalueRef::bind(p.as_pointer()),
                    x.clone(),
                    RvalueRef::bind(__tmp_14.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"x"),
                )
            })
        });
        {
            object!(y, (std_unique_ptr_Noisy__Pool_Noisy__Del_), |y| {
                temporary!(__tmp_15: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(__tmp_15 = Rc::new(RefCell::new(4)));
                    Pool_Noisy_::get_1_int_const_char__ref_arr2arr(
                        LvalueRef::bind(p.as_pointer()),
                        y.clone(),
                        RvalueRef::bind(__tmp_15.as_pointer()),
                        Ptr::<i8>::from_string_literal(b"y"),
                    )
                })
            });
        }
        object!(z, (std_unique_ptr_Noisy__Pool_Noisy__Del_), |z| {
            temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_16 = Rc::new(RefCell::new(5)));
                Pool_Noisy_::get_1_int_const_char__ref_arr2arr(
                    LvalueRef::bind(p.as_pointer()),
                    z.clone(),
                    RvalueRef::bind(__tmp_16.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"z"),
                )
            })
        });
        {
            match (
                match (
                    {
                        let mut __tmp_19 =
                            { (({ Pool_Noisy_::chunks(LvalueRef::bind(p.as_pointer())) }) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_19)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std_unique_ptr_Noisy__Pool_Noisy__Del_::operator_arrow(LvalueRef::bind(
                                x.as_pointer(),
                            ))
                        })
                        .with(|__s| __s.s.clone())
                    },
                ) {
                    (__tmp_18, mut __tmp_20) => {
                        __tmp_18
                            .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_20))));
                        (__tmp_18).clone()
                    }
                },
                {
                    ({
                        std_unique_ptr_Noisy__Pool_Noisy__Del_::operator_arrow(LvalueRef::bind(
                            z.as_pointer(),
                        ))
                    })
                    .with(|__s| __s.s.clone())
                },
            ) {
                (__tmp_17, mut __tmp_21) => {
                    __tmp_17.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_21))));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    object!(a, (Any), |a| {
        temporary!(__tmp_22: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Any::constructor_2_1(
            a.clone(),
            RvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(5)))),
        )
    });
    object!(b, (Any), |b| {
        temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Any::constructor_2_2(
            b.clone(),
            RvalueRef::bind(temporary!(
                __tmp_23 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(
                        b"a long string that is on the heap for sure",
                    ))
                    .to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
        )
    });
    object!(c, Any::constructor_3(LvalueRef::bind(b.as_pointer())));
    match (({ Any::get_8_class_std_basic_string_char_(LvalueRef::bind(c.as_pointer())) }),) {
        (__tmp_24,) => {
            let __s = (Ptr::<i8>::from_string_literal(b"!")).to_c_bytes();
            __tmp_24.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        }
    };
    assign!(a = c);
    {
        match (
            match (
                {
                    let mut __tmp_27 = {
                        (((*({
                            Any::get_8_class_std_basic_string_char_(LvalueRef::bind(a.as_pointer()))
                        })
                        .upgrade()
                        .deref())
                        .len()
                            - 1) as u64)
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_27)));
                    libcc2rs::cout()
                },
                { (({ Any::get_8_int(LvalueRef::bind(b.as_pointer())) }).is_null()) },
            ) {
                (__tmp_26, mut __tmp_28) => {
                    __tmp_26.with_mut(|__v: &mut Stream| __v.put((__tmp_28)));
                    (__tmp_26).clone()
                }
            },
            {
                ({
                    let mut __tmp_30 = {
                        ({
                            Any::get_8_class_std_basic_string_char_(LvalueRef::bind(b.as_pointer()))
                        })
                    };
                    let __n = (*__tmp_30.upgrade().deref()).len() - 2;
                    __tmp_30.decay().offset((__n) as isize)
                }
                .read())
            },
        ) {
            (__tmp_25, mut __tmp_29) => {
                __tmp_25.with_mut(|__v: &mut Stream| __v.put((__tmp_29)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        let del: Value<FnPtr<fn(Ptr<Noisy>)>> = Rc::new(RefCell::new(
            FnPtr::<fn(Ptr<Noisy>)>::new(|mut n: Ptr<Noisy>| {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"del")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    let __p = n;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
            }),
        ));
        object!(
            s,
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_1(
                {
                    let __p = Ptr::alloc(<Noisy as ZeroInitialization>::zero_init());
                    {
                        temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        Noisy::constructor_1(
                            __p.clone(),
                            6,
                            ParameterObject::bind(temporary!(
                                __tmp_31 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"s")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            )),
                        )
                    };
                    __p
                },
                { (*del.borrow()).copy_from() }
            )
        );
        object!(
            t,
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_2(
                LvalueRef::bind(s.as_pointer())
            )
        );
        object!(
            u,
            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_3(
                RvalueRef::bind(s.as_pointer())
            )
        );
        {
            temporary!(__tmp_32: Value<Shared_Noisy___lambda_at_program_allocators_cpp_220_16__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_32,
                    Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::constructor_2(
                        __tmp_32.as_pointer(),
                        LvalueRef::bind(u.as_pointer())
                    )
                );
                Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::copy_assign(
                    LvalueRef::bind(t.as_pointer()),
                    ParameterObject::bind(__tmp_32.as_pointer()),
                )
            })
        };
        {
            match (
                {
                    let mut __tmp_34 = {
                        ({
                            Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::count(
                                LvalueRef::bind(t.as_pointer()),
                            )
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_34)));
                    libcc2rs::cout()
                },
                {
                    ({
                        Shared_Noisy___lambda_at_program_allocators_cpp_220_16__::operator_arrow(
                            LvalueRef::bind(u.as_pointer()),
                        )
                    })
                    .with(|__s| __s.id)
                },
            ) {
                (__tmp_33, mut __tmp_35) => {
                    __tmp_33.with_mut(|__v: &mut Stream| __v.put((__tmp_35)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    let raw_: Value<Box<[u8]>> = Rc::new(RefCell::new(
        (0..16).map(|_| Default::default()).collect::<Box<[u8]>>(),
    ));
    let v: Value<u32> = Rc::new(RefCell::new(16909060_u32));
    {
        let mut __tmp_36 = { (raw_.decay().offset((1) as isize)).to_any() };
        (__tmp_36).memcpy(&((v.as_pointer()).to_any()), (4_usize));
        ((__tmp_36).clone())
    };
    let h: Value<u16> = Rc::new(RefCell::new(0_u16));
    {
        let mut __tmp_37 = { (h.as_pointer()).to_any() };
        (__tmp_37).memcpy(&((raw_.decay().offset((1) as isize)).to_any()), (2_usize));
        ((__tmp_37).clone())
    };
    {
        match (
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.with_flags(Stream::HEX, Stream::BASEFIELD)
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(({ (*h.borrow()) })));
                    libcc2rs::cout()
                }
            },
            { ({ to_integer_3(({ (*raw_.borrow())[(4) as usize] }) | (240_u8)) }) },
        ) {
            (__tmp_38, mut __tmp_39) => {
                __tmp_38.with_mut(|__v: &mut Stream| __v.put((__tmp_39)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn to_integer_3(mut b: u8) -> i32 {
    return (b as i32);
}
pub fn exchange_1(
    object: LvalueRef<Ptr<Arena_Block>>,
    value: LvalueRef<Ptr<Arena_Block>>,
) -> Ptr<Arena_Block> {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: Ptr<Arena_Block> = (object.read());
    object.write((value.read()));
    return old;
}
pub fn type_info_of_2(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_4> = (*first_5.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_4 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_5.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_5.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_5.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_4 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_4>,
}
libcc2rs::shared_static!(
    static first_5: Value<Ptr<Node_4>> = Rc::new(RefCell::new(Ptr::<Node_4>::null()));
);
impl Constructor<(RvalueRef<Self>,)>
    for std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__::constructor_6(__return.clone(), RvalueRef::bind((args ).clone() )) ;
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_Noisy__Pool_Noisy__Del_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Noisy__Pool_Noisy__Del_::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Pool_Noisy__Slotarrarr__std_default_delete_Pool_Noisy__Slotarrarr__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
