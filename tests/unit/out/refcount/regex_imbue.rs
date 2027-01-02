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
impl std_reverse_iterator_wchar_t_ptr_ {
    pub fn constructor_2(this: Ptr<Self>, mut base: Ptr<i32>) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, base_).cloned();
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        let mut position: Ptr<i32> = field!(this, base_).cloned();
        position.prefix_dec();
        return LvalueRef::bind(position);
    }
    pub fn operator_inc_8(this: LvalueRef<Self>) -> LvalueRef<std_reverse_iterator_wchar_t_ptr_> {
        let this = this.as_pointer();
        field!(this, base_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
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
        NotEqualComparable::is_not_equal((temporary!(__tmp_0,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_1,   { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator_wchar_t_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_wchar_t_ptr_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { { std_reverse_iterator_wchar_t_ptr_::base(LvalueRef::bind((a).clone())) } } != {
        { std_reverse_iterator_wchar_t_ptr_::base(LvalueRef::bind((b).clone())) }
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
thread_local!(
    pub static in_place_index_3: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn __cpp2rust_copied_4(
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
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_8(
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
pub fn __cpp2rust_copy_allocator_9(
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
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_3(
        this: Ptr<Self>,
        mut first: std_reverse_iterator_wchar_t_ptr_,
        mut last: std_reverse_iterator_wchar_t_ptr_,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_class_std_reverse_iterator_wchar_t_ptr__void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
thread_local!(
    pub static npos_11: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_add_12(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__concat(
            __return.clone(),
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((a ).clone()) , )
            },
            field!(a, size_).read(),
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((b ).clone()) , )
            },
            field!(b, size_).read(),
        )
    };
    return;
}
pub fn operator_eq_13(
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
pub fn operator_le_14(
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
pub type anon_15 = usize;
pub const anon_15___local: anon_15 = 3;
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
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_6: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_6,   { __cpp2rust_copied_4 ( __tmp_6.as_pointer() , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ) ))
        };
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
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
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
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                },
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
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                n,
                c,
            )
        };
    }
    pub fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_75 ( LvalueRef::bind(this.clone()) , chars , ) }   ).as_pointer() ) ;
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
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
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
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
    pub fn rbegin_28(this: LvalueRef<Self>) -> std_reverse_iterator_wchar_t_ptr_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_wchar_t_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_wchar_t_ptr_::constructor_2(__v.as_pointer(), {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind(this.clone()),
                )
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend_30(this: LvalueRef<Self>) -> std_reverse_iterator_wchar_t_ptr_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_wchar_t_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_wchar_t_ptr_::constructor_2(__v.as_pointer(), {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_15___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_15___local as usize
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if n > field!(this, capacity_).read() {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) , n , )
            };
        }
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn operator_index_48(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                    LvalueRef::bind(this.clone()),
                )
            })
            .offset((pos) as isize),
        );
    }
    pub fn operator_index_49(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef ::bind ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) ) ;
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
    pub fn operator_add_assign_65(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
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
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            if {
                __cpp2rust_takes_memory_6(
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
                {
                    __cpp2rust_move_allocator_7(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                };
            } else {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
                };
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear ( LvalueRef::bind((other ).clone()) , )
                };
            }
        }
        return LvalueRef::bind((this).clone());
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
    pub fn assign_75(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) , (chars ).clone() ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) }   , ) }   ).as_pointer() ) ;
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
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        mut pos: usize,
        mut n: usize,
    ) {
        let this = this.const_cast();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::substr"),
            )
        };
        {
            temporary!(__tmp_7: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_9(__return.clone(), ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit ( LvalueRef::bind(this.clone()) , pos , n , ) }   , LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> i32 {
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
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_8 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_16(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_8.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
                        char_traits_lt_17(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_17(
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
    fn __concat(
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        mut a: Ptr<i32>,
        mut a_n: usize,
        mut b: Ptr<i32>,
        mut b_n: usize,
    ) {
        let string: Ptr<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        > = __return.clone();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return.clone(),
        );
        let _returned_string = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::reserve_44(
                LvalueRef::bind((string).clone()),
                (a_n).wrapping_add(b_n),
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind((string).clone()),
                (a).clone(),
                a_n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind((string).clone()),
                (b).clone(),
                b_n,
            )
        };
        _returned_string.release();
        return;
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
            std::process::abort();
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
                (0..(n).wrapping_add(1_usize))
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
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_5(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            field!(this, data_).write(field!(other, data_).cloned());
            field!(this, size_).write(field!(other, size_).read());
            field!(this, capacity_).write(field!(other, capacity_).read());
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind((other ).clone()) , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear(
                    LvalueRef::bind((other).clone()),
                )
            };
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (n < (2_usize).wrapping_mul({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this.clone()),
            )
        })) && (n > (anon_15___local as usize))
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
    pub fn append_61_class_std_reverse_iterator_wchar_t_ptr__void(
        this: LvalueRef<Self>,
        first: std_reverse_iterator_wchar_t_ptr_,
        last: std_reverse_iterator_wchar_t_ptr_,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let first: Value<std_reverse_iterator_wchar_t_ptr_> = Rc::new(RefCell::new(first));
        let last: Value<std_reverse_iterator_wchar_t_ptr_> = Rc::new(RefCell::new(last));
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while {
            operator_ne_1(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,  (  { std_reverse_iterator_wchar_t_ptr_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer().read()  , )
                };
            }
            std_reverse_iterator_wchar_t_ptr_::operator_inc_8(LvalueRef::bind(first.as_pointer()));
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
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
                __cpp2rust_replaces_allocator_8(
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
                __cpp2rust_copy_allocator_9(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_73 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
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
pub fn __cpp2rust_locale_lock_19() -> LvalueRef<bool> {
    return LvalueRef::bind(locked_20.with(|v| v.as_pointer()));
}
thread_local!(
    pub static none_21: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static ctype_22: Value<i32> = Rc::new(RefCell::new(1));
);
thread_local!(
    pub static numeric_23: Value<i32> = Rc::new(RefCell::new(1 << 1));
);
thread_local!(
    pub static collate_24: Value<i32> = Rc::new(RefCell::new(1 << 2));
);
thread_local!(
    pub static time_25: Value<i32> = Rc::new(RefCell::new(1 << 3));
);
thread_local!(
    pub static monetary_26: Value<i32> = Rc::new(RefCell::new(1 << 4));
);
thread_local!(
    pub static messages_27: Value<i32> = Rc::new(RefCell::new(1 << 5));
);
thread_local!(
    pub static all_28: Value<i32> = Rc::new(RefCell::new((1 << 6) - 1));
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
                ({ __cpp2rust_locale_lock_19() }).as_pointer()
            ))
        );
        if field!(this, index_).read() == 0_usize {
            field!(this, index_)
                .write({ *(*last_29.with(Value::clone).borrow_mut()).prefix_inc() });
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
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_30() }).as_pointer();
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                ({ __cpp2rust_locale_lock_19() }).as_pointer()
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
            temporary!(__tmp_9: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_locale::constructor_7(
                this.clone(),
                LvalueRef::bind((other).clone()),
                LvalueRef::bind(temporary!(
                    __tmp_9,
                    std_locale::constructor_3(__tmp_9.as_pointer(), (name).clone())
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
pub fn __cpp2rust_is_classic_31(name: LvalueRef<Const<Vec<i8>>>) -> bool {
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
                basic_string_operator_EqualEqual_32(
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
                ({ __cpp2rust_locale_lock_19() }).as_pointer()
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
        field!({ ((*this.upgrade().deref()).facets).element(index) }, facet).write((facet).clone());
        field!(
            { ((*this.upgrade().deref()).facets).element(index) },
            category
        )
        .write(category);
        field!(
            { ((*this.upgrade().deref()).facets).element(index) },
            is_made
        )
        .write(is_made);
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
                    ({ __cpp2rust_locale_lock_19() }).as_pointer()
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
                field!({ ((*this.upgrade().deref()).facets).element(index) }, facet)
                    .write((facet).clone());
                field!(
                    { ((*this.upgrade().deref()).facets).element(index) },
                    category
                )
                .write(category);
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
                ({ __cpp2rust_locale_lock_19() }).as_pointer()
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
                        match ({ ((*this.upgrade().deref()).names).element(i as usize) }, {
                            ((*other.upgrade().deref()).names).element(i as usize)
                        }) {
                            (__tmp_10, __tmp_11) => {
                                __tmp_10.write({ (*__tmp_11.upgrade().deref()).clone() });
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
                        let mut __tmp_12 = {
                            {
                                let __idx0 = (i) as usize;
                                kinds_33.with(|rc| rc.borrow()[__idx0].clone())
                            }
                        };
                        let __s = (__tmp_12).to_c_bytes();
                        (*result.borrow_mut()).append_chars(&__s);
                    };
                    {
                        (*result.borrow_mut()).append_chars(&['=' as i8]);
                    };
                    {
                        let mut __tmp_13 = {
                            (*({
                                ((*this.upgrade().deref()).names).element(if i < 6 {
                                    {
                                        let __idx0 = (i) as usize;
                                        order_34.with(|rc| rc.borrow()[__idx0])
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
                        (*result.borrow_mut()).append_chars((__tmp_13).chars());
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
                temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_14 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        other.clone(),
                        Ptr::<i8>::from_string_literal(b"LANG"),
                        LvalueRef::bind(__tmp_14.as_pointer()),
                    )
                }
            });
            object!(any, Vec<i8>, |any| {
                temporary!(__tmp_15: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_15 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std___cpp2rust_locale_impl::environment(
                        any.clone(),
                        Ptr::<i8>::from_string_literal(b"LC_ALL"),
                        LvalueRef::bind(__tmp_15.as_pointer()),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while i < 7 {
                    'for_body: {
                        {
                            temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            match (
                                { ((*impl_.upgrade().deref()).names).element(i as usize) },
                                temporary!(
                                    __tmp_18,
                                    if !((*any.borrow()).len() <= 1) {
                                        (__tmp_18.as_pointer()).write((*any.borrow()).clone());
                                    } else {
                                        if i < 6 {
                                            {
                                                std___cpp2rust_locale_impl::environment(
                                                    __tmp_18.as_pointer(),
                                                    {
                                                        let __idx0 = (i) as usize;
                                                        kinds_35
                                                            .with(|rc| rc.borrow()[__idx0].clone())
                                                    },
                                                    LvalueRef::bind(other.as_pointer()),
                                                )
                                            };
                                        } else {
                                            (__tmp_18.as_pointer())
                                                .write((*other.borrow()).clone());
                                        };
                                    }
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
                    i.prefix_inc();
                }
            }
        } else if (*text.borrow()).find_chars(&['=' as i8], 0_usize) != usize::MAX {
            {
                let mut i: i32 = 0;
                'loop_: while i < 6 {
                    'for_body: {
                        let mut begin: usize = {
                            temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            (*text.borrow()).find_chars(
                                (*temporary!(
                                    __tmp_19 = Rc::new(RefCell::new({
                                        let mut __tmp2 = {
                                            let mut __bytes = ({
                                                let __idx0 = (i) as usize;
                                                kinds_35.with(|rc| rc.borrow()[__idx0].clone())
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
                                temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                match (
                                    { ((*impl_.upgrade().deref()).names).element(i as usize) },
                                    temporary!(
                                        __tmp_22 = Rc::new(RefCell::new({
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
                                ) {
                                    (__tmp_20, __tmp_21) => {
                                        __tmp_20.write(
                                            __tmp_21.with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                        );
                                    }
                                }
                            };
                        }
                    }
                    i.prefix_inc();
                }
            }
            match ({ ((*impl_.upgrade().deref()).names).element(6_usize) }, {
                ((*impl_.upgrade().deref()).names).element(0_usize)
            }) {
                (__tmp_23, __tmp_24) => {
                    __tmp_23.write({ (*__tmp_24.upgrade().deref()).clone() });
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
                if { __cpp2rust_is_classic_31(LvalueRef::bind((it).clone())) } {
                    {
                        let __s = (Ptr::<i8>::from_string_literal(b"C")).to_c_bytes();
                        it.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                    };
                } else if {
                    temporary!(__tmp_25: Value<std___cpp2rust_c_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    !({
                        std___cpp2rust_c_locale::is_valid(LvalueRef::bind(temporary!(
                            __tmp_25,
                            std___cpp2rust_c_locale::constructor_1(
                                __tmp_25.as_pointer(),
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
        let _ = classic_36.with(|_| ());
        return LvalueRef::bind(classic_36.with(|v| v.as_pointer()));
    }
}
pub fn __cpp2rust_global_locale_30() -> LvalueRef<std_locale> {
    let _ = global_37.with(|_| ());
    return LvalueRef::bind(global_37.with(|v| v.as_pointer()));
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
        let global: Ptr<std_locale> = ({ __cpp2rust_global_locale_30() }).as_pointer();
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
                    ({ __cpp2rust_locale_lock_19() }).as_pointer()
                ))
            );
            swap(
                (field_ptr!(global, impl__)).bind_lvalue(),
                (field_ptr!(old, impl__)).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_27: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (temporary!(__tmp_27, {
                std_locale::name(LvalueRef::bind((loc).clone()), __tmp_27.as_pointer())
            }),)
            {
                (__tmp_26,) => (Ptr::<i8>::from_string_literal(b"*")).with_c_str(|__s| {
                    (*__tmp_26.upgrade().deref())
                        [..(*__tmp_26.upgrade().deref()).len().saturating_sub(1)]
                        != *__s
                }),
            }
        } {
            {
                temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                libcc2rs::c_setlocale(
                    6,
                    temporary!(__tmp_28, {
                        std_locale::name(LvalueRef::bind((loc).clone()), __tmp_28.as_pointer())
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
pub struct std___cpp2rust_standard_facet_std_ctype_char__ {}
impl std___cpp2rust_standard_facet_std_ctype_char__ {
    pub fn make(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_char_> {
        let loc = loc.const_cast();
        let name: Ptr<Vec<i8>> =
            ({ std_locale::__name_of(LvalueRef::bind((loc).clone()), 1 as i32) }).const_cast();
        if { __cpp2rust_is_classic_31(LvalueRef::bind((name).clone())) } {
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
        if { __cpp2rust_is_classic_31(LvalueRef::bind((name).clone())) } {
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
pub fn __cpp2rust_find_facet_38(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_ctype_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_39.with(|v| v.as_pointer())),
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
                LvalueRef::bind(id_39.with(|v| v.as_pointer())),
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
pub fn __cpp2rust_find_facet_40(
    loc: LvalueRef<Const<std_locale>>,
) -> Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_41.with(|v| v.as_pointer())),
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
                LvalueRef::bind(id_41.with(|v| v.as_pointer())),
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
pub fn __cpp2rust_find_facet_42(loc: LvalueRef<Const<std_locale>>) -> Ptr<std_numpunct_char_> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_locale_facet> = {
        std_locale::__find(
            LvalueRef::bind((loc).clone()),
            LvalueRef::bind(id_43.with(|v| v.as_pointer())),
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
                LvalueRef::bind(id_43.with(|v| v.as_pointer())),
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
pub fn use_facet_44(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_ctype_char_> =
        { __cpp2rust_find_facet_38(LvalueRef::bind((loc).clone())) };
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
pub fn use_facet_45(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___> =
        { __cpp2rust_find_facet_40(LvalueRef::bind((loc).clone())) };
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
pub fn use_facet_46(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.const_cast();
    let mut found: Ptr<std_numpunct_char_> =
        { __cpp2rust_find_facet_42(LvalueRef::bind((loc).clone())) };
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
    static locked_20: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    static last_29: Value<usize> = Rc::new(RefCell::new(0_usize));
);
thread_local!(
    static kinds_33: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    static order_34: Value<Box<[i32]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([0, 1, 3, 2, 4, 5])));
);
thread_local!(
    static kinds_35: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"LC_CTYPE"),
        Ptr::<i8>::from_string_literal(b"LC_NUMERIC"),
        Ptr::<i8>::from_string_literal(b"LC_COLLATE"),
        Ptr::<i8>::from_string_literal(b"LC_TIME"),
        Ptr::<i8>::from_string_literal(b"LC_MONETARY"),
        Ptr::<i8>::from_string_literal(b"LC_MESSAGES"),
    ])));
);
thread_local!(
    static classic_36: Value<std_locale> = {
        let __static: Value<std_locale> = {
            let __v: Value<std_locale> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_locale::constructor_3(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"C"));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                classic_36.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static global_37: Value<std_locale> = {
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
                global_37.with(Value::clone).as_pointer(),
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
                LvalueRef::bind(({ generic_category_47() }).const_cast()),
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
                category_: (({ generic_category_47() }).const_cast()),
            }
        }
    }
}
impl std_error_code {
    pub fn constructor_3_1(this: Ptr<Self>, mut e: std_io_errc) {
        this.write({ make_error_code_48(e) });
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
                LvalueRef::bind(({ system_category_49() }).const_cast()),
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
                category_: (({ system_category_49() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_50(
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
            temporary!(__tmp_29: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_29 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_50(
                    LvalueRef::bind(__tmp_29.as_pointer()),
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
                    LvalueRef::bind(({ generic_category_47() }).const_cast()),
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
pub fn generic_category_47() -> LvalueRef<Const<std_error_category>> {
    let _ = category_51.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_51.with(|v| v.as_pointer()), __base));
}
pub fn system_category_49() -> LvalueRef<Const<std_error_category>> {
    let _ = category_52.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_52.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_30, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_30.as_pointer(),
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
            temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_31 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_32, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_32.as_pointer(),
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
            temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_33 = Rc::new(RefCell::new({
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
            temporary!(__tmp_34: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_34 = Rc::new(RefCell::new({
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
    static category_51: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_51.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static category_52: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_52.with(Value::clone).as_pointer(),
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
pub fn operator_bitand_53(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitor_54(mut a: std__Ios_Fmtflags, mut b: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitnot_55(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub fn operator_bitor_assign_56(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_54(a.read(), b) } }, (a).clone()) {
            (__tmp_36, __tmp_35) => {
                __tmp_35.write(__tmp_36);
                __tmp_35
            }
        },
    );
}
pub fn operator_bitand_assign_57(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitand_53(a.read(), b) } }, (a).clone()) {
            (__tmp_38, __tmp_37) => {
                __tmp_37.write(__tmp_38);
                __tmp_37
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
pub fn operator_bitor_58(mut a: std__Ios_Openmode, mut b: std__Ios_Openmode) -> std__Ios_Openmode {
    return ((a as i32) | (b as i32)) as std__Ios_Openmode;
}
pub type std__Ios_Iostate = i32;
pub const std__Ios_Iostate__S_goodbit: std__Ios_Iostate = 0;
pub const std__Ios_Iostate__S_badbit: std__Ios_Iostate = 1;
pub const std__Ios_Iostate__S_eofbit: std__Ios_Iostate = 2;
pub const std__Ios_Iostate__S_failbit: std__Ios_Iostate = 4;
pub fn operator_bitand_59(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub fn operator_bitor_60(mut a: std__Ios_Iostate, mut b: std__Ios_Iostate) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub fn operator_bitor_assign_61(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_60(a.read(), b) } }, (a).clone()) {
            (__tmp_40, __tmp_39) => {
                __tmp_39.write(__tmp_40);
                __tmp_39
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
pub fn iostream_category_62() -> LvalueRef<Const<std_error_category>> {
    let _ = category_63.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_63.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_48(mut code: std_io_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            code as i32,
            LvalueRef::bind(({ iostream_category_62() }).const_cast()),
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
    pub static boolalpha_64: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_boolalpha));
);
thread_local!(
    pub static dec_65: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_dec));
);
thread_local!(
    pub static fixed_66: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_fixed));
);
thread_local!(
    pub static hex_67: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_hex));
);
thread_local!(
    pub static internal_68: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_internal));
);
thread_local!(
    pub static left_69: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_left));
);
thread_local!(
    pub static oct_70: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new(std__Ios_Fmtflags__S_oct));
);
thread_local!(
    pub static right_71: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_right));
);
thread_local!(
    pub static scientific_72: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_scientific));
);
thread_local!(
    pub static showbase_73: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showbase));
);
thread_local!(
    pub static showpoint_74: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpoint));
);
thread_local!(
    pub static showpos_75: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_showpos));
);
thread_local!(
    pub static skipws_76: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_skipws));
);
thread_local!(
    pub static unitbuf_77: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_unitbuf));
);
thread_local!(
    pub static uppercase_78: Value<std__Ios_Fmtflags> =
        Rc::new(RefCell::new(std__Ios_Fmtflags__S_uppercase));
);
thread_local!(
    pub static adjustfield_79: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_54(
            { operator_bitor_54(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right) },
            std__Ios_Fmtflags__S_internal,
        )
    }));
);
thread_local!(
    pub static basefield_80: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_54(
            { operator_bitor_54(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct) },
            std__Ios_Fmtflags__S_hex,
        )
    }));
);
thread_local!(
    pub static floatfield_81: Value<std__Ios_Fmtflags> = Rc::new(RefCell::new({
        operator_bitor_54(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    }));
);
thread_local!(
    pub static badbit_82: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_badbit));
);
thread_local!(
    pub static eofbit_83: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_eofbit));
);
thread_local!(
    pub static failbit_84: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_failbit));
);
thread_local!(
    pub static goodbit_85: Value<std__Ios_Iostate> =
        Rc::new(RefCell::new(std__Ios_Iostate__S_goodbit));
);
thread_local!(
    pub static app_86: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_app));
);
thread_local!(
    pub static ate_87: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_ate));
);
thread_local!(
    pub static binary_88: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_bin));
);
thread_local!(
    pub static in_89: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_in));
);
thread_local!(
    pub static out_90: Value<std__Ios_Openmode> = Rc::new(RefCell::new(std__Ios_Openmode__S_out));
);
thread_local!(
    pub static trunc_91: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_trunc));
);
thread_local!(
    pub static __noreplace_92: Value<std__Ios_Openmode> =
        Rc::new(RefCell::new(std__Ios_Openmode__S_noreplace));
);
thread_local!(
    pub static beg_93: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_beg));
);
thread_local!(
    pub static cur_94: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_cur));
);
thread_local!(
    pub static end_95: Value<std__Ios_Seekdir> = Rc::new(RefCell::new(std__Ios_Seekdir__S_end));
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
        operator_bitor_assign_56(LvalueRef::bind(field_ptr!(this, flags_)), flags);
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
            operator_bitor_54(
                { operator_bitand_53(field!(this, flags_).read(), { operator_bitnot_55(mask) }) },
                { operator_bitand_53(flags, mask) },
            )
        };
        field!(this, flags_).write(__rhs);
        return old;
    }
    pub fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_pointer();
        operator_bitand_assign_57(LvalueRef::bind(field_ptr!(this, flags_)), {
            operator_bitnot_55(mask)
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
        let mut old: bool = synced_96.with(|rc| *rc.borrow());
        synced_96.with(|rc| *rc.borrow_mut() = sync);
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
        return (*next_97.with(Value::clone).borrow_mut()).postfix_inc();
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
            .write({ operator_bitor_54(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) });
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
            operator_bitor_assign_61(
                LvalueRef::bind(field_ptr!(this, state_)),
                1 as std__Ios_Iostate,
            );
            if ({ operator_bitand_59(field!(this, exceptions_).read(), 1 as std__Ios_Iostate) })
                != 0
            {
                {
                    temporary!(__tmp_41: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_ios_base_failure as ZeroInitialization>::zero_init(),
                            );
                            std_ios_base_failure::constructor_2(
                                __p.clone(),
                                Ptr::<i8>::from_string_literal(b"ios_base::iword"),
                                LvalueRef::bind(temporary!(
                                    __tmp_41,
                                    std_error_code::constructor_3_1(
                                        __tmp_41.as_pointer(),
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
thread_local!(
    static category_63: Value<std___cpp2rust_iostream_category> = {
        let __static: Value<std___cpp2rust_iostream_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_iostream_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_iostream_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_63.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static synced_96: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    static next_97: Value<i32> = Rc::new(RefCell::new(0));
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
    pub fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return {
            std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
                this.clone(),
            ))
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
                temporary!(__tmp_42: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_42 = Rc::new(RefCell::new(({ char_traits_eof_100() }) as i32))
                    );
                    char_traits_eq_int_type_101(
                        LvalueRef::bind(c.as_pointer()),
                        LvalueRef::bind(__tmp_42.as_pointer()),
                    )
                }
            } {
                break;
            }
            let __rhs = ({ char_traits_to_char_type_102(LvalueRef::bind(c.as_pointer())) }) as i8;
            elem!(chars, read).write(__rhs);
            read.prefix_inc();
        }
        return read;
    }
    fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ char_traits_eof_100() }) as i32;
    }
    fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        if {
            temporary!(__tmp_43: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_43 = Rc::new(RefCell::new({
                        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                            LvalueRef::bind(this.clone()),
                        )
                    }))
                );
                temporary!(__tmp_44 = Rc::new(RefCell::new(({ char_traits_eof_100() }) as i32)));
                char_traits_eq_int_type_101(
                    LvalueRef::bind(__tmp_43.as_pointer()),
                    LvalueRef::bind(__tmp_44.as_pointer()),
                )
            }
        } {
            return ({ char_traits_eof_100() }) as i32;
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
        return ({ char_traits_eof_100() }) as i32;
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
                temporary!(__tmp_45: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_46: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_45 = Rc::new(RefCell::new({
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
                    temporary!(
                        __tmp_46 = Rc::new(RefCell::new(({ char_traits_eof_100() }) as i32))
                    );
                    char_traits_eq_int_type_101(
                        LvalueRef::bind(__tmp_45.as_pointer()),
                        LvalueRef::bind(__tmp_46.as_pointer()),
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
        return ({ char_traits_eof_100() }) as i32;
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
    pub static id_39: Value<std_locale_id> = Rc::new(RefCell::new({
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
            temporary!(__tmp_47: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ctype_byname_char_::constructor_2(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_47 = Rc::new(RefCell::new({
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
            .write({ __cpp2rust_is_classic_31(LvalueRef::bind((name).clone())) });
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
            let mut __tmp_48 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_48)) {
                ((__tmp_48) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_48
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
                let mut __tmp_49 = { (text.read()) as i8 };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_49);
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
    pub static id_43: Value<std_locale_id> = Rc::new(RefCell::new({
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
        if !({ __cpp2rust_is_classic_31(LvalueRef::bind((name).clone())) }) {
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
                    temporary!(__tmp_50: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        field!(field!(this, __base), grouping_).write(
                            (temporary!(__tmp_50, {
                                __cpp2rust_grouping_120(
                                    __tmp_50.as_pointer(),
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
pub fn __cpp2rust_group_121(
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
                    let mut __tmp_51 = { index!(digits, (i).wrapping_sub(1_usize)).read() };
                    reversed.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_51);
                        (*__b0).push(0)
                    })
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_52: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_52 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_122(
                __return.clone(),
                { basic_string_rbegin_123(LvalueRef::bind(reversed.as_pointer())) },
                { basic_string_rend_124(LvalueRef::bind(reversed.as_pointer())) },
                LvalueRef::bind(__tmp_52.as_pointer()),
            )
        }
    };
    return;
}
pub fn __cpp2rust_put_125(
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
        operator_bitand_53(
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
    pub static id_41: Value<std_locale_id> = Rc::new(RefCell::new({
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
            operator_bitand_53(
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
            use_facet_46(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        return {
            temporary!(__tmp_53: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_53,
                    if value {
                        {
                            std_numpunct_char_::truename(
                                LvalueRef::bind((names).clone()),
                                __tmp_53.as_pointer(),
                            )
                        };
                    } else {
                        {
                            std_numpunct_char_::falsename(
                                LvalueRef::bind((names).clone()),
                                __tmp_53.as_pointer(),
                            )
                        };
                    }
                );
                __cpp2rust_put_125(
                    out,
                    LvalueRef::bind((stream).clone()),
                    fill,
                    LvalueRef::bind(__tmp_53.as_pointer()),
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
                operator_bitor_54(
                    {
                        operator_bitor_54(
                            {
                                operator_bitand_53(flags, {
                                    operator_bitnot_55({
                                        operator_bitor_54(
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
            operator_bitand_53(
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
            operator_bitand_53(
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
                    let mut __tmp_54 = {
                        { std_ctype_char_::widen_10(LvalueRef::bind((kinds).clone()), text.read()) }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_54);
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
            operator_bitand_53(
                { std_ios_base::flags_4(LvalueRef::bind((stream).clone())) },
                74 as std__Ios_Fmtflags,
            )
        };
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_44(LvalueRef::bind(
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
                temporary!(__tmp_55: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    (*prefix.borrow_mut()) = (temporary!(__tmp_55,   { std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen ( __tmp_55.as_pointer() , LvalueRef ::bind ( (kinds ).clone() ) , if upper { Ptr::<i8 >::from_string_literal(b"0X" ) } else { Ptr::<i8 >::from_string_literal(b"0x" ) } , ) }   ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ;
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
                let mut __tmp_56 = {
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
                    (*__b0).push(__tmp_56);
                    (*__b0).push(0)
                })
            };
            value = { (value).wrapping_div(radix as u64) };
        }
        object!(digits, Vec<i8>, |digits| {
            temporary!(__tmp_57: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_57 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_122(
                    digits.clone(),
                    { basic_string_rbegin_123(LvalueRef::bind(reversed.as_pointer())) },
                    { basic_string_rend_124(LvalueRef::bind(reversed.as_pointer())) },
                    LvalueRef::bind(__tmp_57.as_pointer()),
                )
            }
        });
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_46(LvalueRef::bind(
                ({ std_ios_base::_M_getloc(LvalueRef::bind((stream).clone())) }).const_cast(),
            ))
        })
        .const_cast();
        {
            temporary!(__tmp_59: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_58: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                (*digits.borrow_mut()) = (temporary!(__tmp_58, {
                    temporary!(__tmp_59, {
                        std_numpunct_char_::grouping(
                            LvalueRef::bind((marks).clone()),
                            __tmp_59.as_pointer(),
                        )
                    });
                    __cpp2rust_group_121(
                        __tmp_58.as_pointer(),
                        LvalueRef::bind(digits.as_pointer()),
                        { std_numpunct_char_::thousands_sep(LvalueRef::bind((marks).clone())) },
                        LvalueRef::bind(__tmp_59.as_pointer()),
                    )
                }))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
            }
        };
        if (has_base) && (radix == 8_u32) {
            {
                temporary!(__tmp_60: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<RandomAccessIterator<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(
                            __tmp_60,
                            Constructor::construct(
                                __tmp_60.as_pointer(),
                                (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                                    digits.decay()
                                ))))
                                .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_126(
                            __v.as_pointer(),
                            LvalueRef::bind(digits.as_pointer()),
                            ParameterObject::bind(__tmp_60.as_pointer()),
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
            temporary!(__tmp_61: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_61 = Rc::new(RefCell::new({
                        let mut __s = { (*prefix.borrow()).clone() };
                        __s.append_chars((*digits.borrow()).chars());
                        __s
                    }))
                );
                __cpp2rust_put_125(
                    out,
                    LvalueRef::bind((stream).clone()),
                    fill,
                    LvalueRef::bind(__tmp_61.as_pointer()),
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
            operator_bitand_53(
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
            let mut __tmp_62 = {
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
            (*format.borrow_mut()).append_chars(&[__tmp_62]);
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
                let mut __tmp_63 = { (text).data() };
                let mut __tmp_64 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (__tmp_64) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_64) - 1);
                    (__tmp_63).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_63, __n).write(0);
                }
                __b.len() as i32
            };
        } else {
            {
                let mut __tmp_65 = { (text).data() };
                let mut __tmp_66 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (__tmp_66) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_66) - 1);
                    (__tmp_65).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_65, __n).write(0);
                }
                __b.len() as i32
            };
        }
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_44(LvalueRef::bind(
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
                let mut __tmp_67 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_67);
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
                let mut __tmp_68 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_68);
                    (*__b0).push(0)
                })
            };
            {
                let mut __tmp_69 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element((next).wrapping_add(1_usize)).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_69);
                    (*__b0).push(0)
                })
            };
            next = { (next).wrapping_add(2_usize) };
        }
        let mut prefix: usize = (*result.borrow()).len() - 1;
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_46(LvalueRef::bind(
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
                let mut __tmp_70 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                digits.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_70);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_72: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_71 = {
                    if is_hex {
                        (*digits.borrow()).clone()
                    } else {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                temporary!(__tmp_72, {
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind((marks).clone()),
                                        __tmp_72.as_pointer(),
                                    )
                                });
                                __cpp2rust_group_121(
                                    __v.as_pointer(),
                                    LvalueRef::bind(digits.as_pointer()),
                                    {
                                        std_numpunct_char_::thousands_sep(LvalueRef::bind(
                                            (marks).clone(),
                                        ))
                                    },
                                    LvalueRef::bind(__tmp_72.as_pointer()),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                };
                (*result.borrow_mut()).append_chars((__tmp_71).chars());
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
                let mut __tmp_73 =
                    { { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) } };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_73);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        'loop_: while next < end {
            'for_body: {
                {
                    let mut __tmp_74 = {
                        {
                            std_ctype_char_::widen_10(
                                LvalueRef::bind((kinds).clone()),
                                (text).element(next).read(),
                            )
                        }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_74);
                        (*__b0).push(0)
                    })
                };
            }
            next.prefix_inc();
        }
        return {
            __cpp2rust_put_125(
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
            operator_bitand_53(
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
            let mut __tmp_75 = {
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
            (*format.borrow_mut()).append_chars(&[__tmp_75]);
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
                let mut __tmp_76 = { (text).data() };
                let mut __tmp_77 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(value).into()]))
                });
                if (__tmp_77) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_77) - 1);
                    (__tmp_76).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_76, __n).write(0);
                }
                __b.len() as i32
            };
        } else {
            {
                let mut __tmp_78 = { (text).data() };
                let mut __tmp_79 = { (text).size() };
                let __b = (format.decay()).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(precision).into(), (value).into()]),
                    )
                });
                if (__tmp_79) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_79) - 1);
                    (__tmp_78).write_c_bytes(&__b[..__n]);
                    elem!(__tmp_78, __n).write(0);
                }
                __b.len() as i32
            };
        }
        let kinds: Ptr<std_ctype_char_> = ({
            use_facet_44(LvalueRef::bind(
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
                let mut __tmp_80 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_80);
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
                let mut __tmp_81 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_81);
                    (*__b0).push(0)
                })
            };
            {
                let mut __tmp_82 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element((next).wrapping_add(1_usize)).read(),
                        )
                    }
                };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_82);
                    (*__b0).push(0)
                })
            };
            next = { (next).wrapping_add(2_usize) };
        }
        let mut prefix: usize = (*result.borrow()).len() - 1;
        let marks: Ptr<std_numpunct_char_> = ({
            use_facet_46(LvalueRef::bind(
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
                let mut __tmp_83 = {
                    {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind((kinds).clone()),
                            (text).element(next).read(),
                        )
                    }
                };
                digits.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_83);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_85: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let mut __tmp_84 = {
                    if is_hex {
                        (*digits.borrow()).clone()
                    } else {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            {
                                temporary!(__tmp_85, {
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind((marks).clone()),
                                        __tmp_85.as_pointer(),
                                    )
                                });
                                __cpp2rust_group_121(
                                    __v.as_pointer(),
                                    LvalueRef::bind(digits.as_pointer()),
                                    {
                                        std_numpunct_char_::thousands_sep(LvalueRef::bind(
                                            (marks).clone(),
                                        ))
                                    },
                                    LvalueRef::bind(__tmp_85.as_pointer()),
                                )
                            };
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    }
                };
                (*result.borrow_mut()).append_chars((__tmp_84).chars());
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
                let mut __tmp_86 =
                    { { std_numpunct_char_::decimal_point(LvalueRef::bind((marks).clone())) } };
                result.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_86);
                    (*__b0).push(0)
                })
            };
            next.prefix_inc();
        }
        'loop_: while next < end {
            'for_body: {
                {
                    let mut __tmp_87 = {
                        {
                            std_ctype_char_::widen_10(
                                LvalueRef::bind((kinds).clone()),
                                (text).element(next).read(),
                            )
                        }
                    };
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_87);
                        (*__b0).push(0)
                    })
                };
            }
            next.prefix_inc();
        }
        return {
            __cpp2rust_put_125(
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
    pub fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_pointer();
        let __rhs = if !((field!(this, buffer_).cloned()).is_null()) {
            state
        } else {
            { operator_bitor_60(state, 1 as std__Ios_Iostate) }
        };
        field!(field!(this, __base), state_).write(__rhs);
        if (({
            operator_bitand_59(
                field!(field!(this, __base), exceptions_).read(),
                field!(field!(this, __base), state_).read(),
            )
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_88: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ::libcc2rs::throw(
                    {
                        let __p =
                            Ptr::alloc(<std_ios_base_failure as ZeroInitialization>::zero_init());
                        std_ios_base_failure::constructor_2(
                            __p.clone(),
                            Ptr::<i8>::from_string_literal(b"basic_ios::clear"),
                            LvalueRef::bind(temporary!(
                                __tmp_88 = Rc::new(RefCell::new({
                                    make_error_code_48(std_io_errc_stream)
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
                operator_bitor_60(field!(field!(this, __base), state_).read(), state)
            })
        };
    }
    pub fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == ((0 as std__Ios_Iostate) as i32);
    }
    pub fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_59(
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
                        use_facet_44(LvalueRef::bind(field_ptr!(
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
        operator_bitor_assign_61(
            LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
            1 as std__Ios_Iostate,
        );
        if (({
            operator_bitand_59(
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
        operator_bitor_assign_61(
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
        let __rhs = { operator_bitor_54(4096 as std__Ios_Fmtflags, 2 as std__Ios_Fmtflags) };
        field!(field!(this, __base), flags_).write(__rhs);
        field!(field!(this, __base), precision_).write(6_isize);
        field!(field!(this, __base), width_).write(0_isize);
        field!(field!(this, __base), exceptions_).write(0 as std__Ios_Iostate);
        field!(this, tie_).write(Ptr::<std_basic_ostream_char__std_char_traits_char__>::null());
        field!(this, has_fill_).write(false);
        field!(this, buffer_).write((buffer).clone());
        field!(field!(this, __base), state_).write(if !((buffer).is_null()) {
            goodbit_85.with(|rc| *rc.borrow())
        } else {
            badbit_82.with(|rc| *rc.borrow())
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
            operator_bitand_53(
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
                    operator_bitand_53(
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
                    temporary!(__tmp_89: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_90: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_89 = Rc::new(RefCell::new({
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
                            __tmp_90 = Rc::new(RefCell::new(({ char_traits_eof_100() }) as i32))
                        );
                        char_traits_eq_int_type_101(
                            LvalueRef::bind(__tmp_89.as_pointer()),
                            LvalueRef::bind(__tmp_90.as_pointer()),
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
                    temporary!(__tmp_91: Value<std_ostreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_ostreambuf_iterator_char__std_char_traits_char__::failed(
                            LvalueRef::bind(temporary!(
                                __tmp_91 = Rc::new(RefCell::new({
                                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_2 ( LvalueRef::bind((  { use_facet_45 ( LvalueRef ::bind ( (  { std_ios_base::_M_getloc ( LvalueRef::bind(field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) , ) }   ).const_cast() ) , ) }   ).const_cast() ) , { ( *out.borrow()  ).clone()  } , LvalueRef ::bind ( field_ptr!(field!(this , __vbase_ptr).cloned() , __base) ) ,   { std_basic_ios_char__std_char_traits_char__::fill_19 ( LvalueRef::bind(field!(this , __vbase_ptr).cloned() ) , ) }   , value , )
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
pub fn operator_shl_127(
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
    pub static __cpp2rust_cout_buffer_128: Value<std___cpp2rust_stdio_buffer_char_> = {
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
                __cpp2rust_cout_buffer_128.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static cout_130: Value<std_basic_ostream_char__std_char_traits_char__> = {
        let __static: Value<std_basic_ostream_char__std_char_traits_char__> = {
            let __v: Value<std_basic_ostream_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_ostream_char__std_char_traits_char__::constructor_1(
                __v.as_pointer(),
                field_ptr!(__cpp2rust_cout_buffer_128.with(|v| v.as_pointer()), __base),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                cout_130.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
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
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_92: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(temporary!(__tmp_92 = Rc::new(RefCell::new(<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ >::default() )))) , LvalueRef ::bind ( (this ).clone() ) , )
            }
        };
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
            temporary!(__tmp_93: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(temporary!(__tmp_93, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(__tmp_93.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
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
            temporary!(__tmp_94: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(temporary!(__tmp_94, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(__tmp_94.as_pointer(), RvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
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
            temporary!(__tmp_95: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(temporary!(__tmp_95, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(__tmp_95.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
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
            temporary!(__tmp_96: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(temporary!(__tmp_96, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(__tmp_96.as_pointer(), RvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {}
pub fn make_shared_131(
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
pub fn operator_eq_132(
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
pub fn operator_eq_133(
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
    pub static icase_134: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_icase,
    ));
);
thread_local!(
    pub static nosubs_135: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_nosubs,
    ));
);
thread_local!(
    pub static collate_136: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_collate,
    ));
);
thread_local!(
    pub static ECMAScript_137: Value<std_regex_constants_syntax_option_type> = Rc::new(
        RefCell::new(std_regex_constants_syntax_option_type___cpp2rust_ECMAScript),
    );
);
thread_local!(
    pub static basic_138: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_basic,
    ));
);
thread_local!(
    pub static extended_139: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_extended,
    ));
);
thread_local!(
    pub static awk_140: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_awk,
    ));
);
thread_local!(
    pub static grep_141: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_grep,
    ));
);
thread_local!(
    pub static egrep_142: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_egrep,
    ));
);
thread_local!(
    pub static __multiline_143: Value<std_regex_constants_syntax_option_type> = Rc::new(
        RefCell::new(std_regex_constants_syntax_option_type___cpp2rust_multiline),
    );
);
thread_local!(
    pub static __polynomial_144: Value<std_regex_constants_syntax_option_type> = Rc::new(
        RefCell::new(std_regex_constants_syntax_option_type___cpp2rust_polynomial),
    );
);
pub fn operator_bitand_145(
    mut a: std_regex_constants_syntax_option_type,
    mut b: std_regex_constants_syntax_option_type,
) -> std_regex_constants_syntax_option_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_syntax_option_type;
}
pub fn operator_bitor_146(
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
    pub static match_default_147: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_default),
    );
);
thread_local!(
    pub static match_not_bol_148: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_bol),
    );
);
thread_local!(
    pub static match_not_eol_149: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_eol),
    );
);
thread_local!(
    pub static match_not_bow_150: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_bow),
    );
);
thread_local!(
    pub static match_not_eow_151: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_eow),
    );
);
thread_local!(
    pub static match_not_null_152: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_null),
    );
);
thread_local!(
    pub static match_continuous_153: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_continuous),
    );
);
thread_local!(
    pub static match_prev_avail_154: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_prev_avail),
    );
);
thread_local!(
    pub static format_default_155: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_default),
    );
);
pub fn operator_bitand_156(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_match_flag_type;
}
pub fn operator_bitor_157(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) | (b as u32)) as std_regex_constants_match_flag_type;
}
pub fn operator_bitnot_158(
    mut a: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return (!(a as u32)) as std_regex_constants_match_flag_type;
}
pub fn operator_bitand_assign_159(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitand_156(a.read(), b) } }, (a).clone()) {
            (__tmp_98, __tmp_97) => {
                __tmp_97.write(__tmp_98);
                __tmp_97
            }
        },
    );
}
pub fn operator_bitor_assign_160(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_157(a.read(), b) } }, (a).clone()) {
            (__tmp_100, __tmp_99) => {
                __tmp_99.write(__tmp_100);
                __tmp_99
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
    pub static error_collate_161: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_collate,
    ));
);
thread_local!(
    pub static error_ctype_162: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_ctype,
    ));
);
thread_local!(
    pub static error_escape_163: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_escape,
    ));
);
thread_local!(
    pub static error_backref_164: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_backref,
    ));
);
thread_local!(
    pub static error_brack_165: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_brack,
    ));
);
thread_local!(
    pub static error_paren_166: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_paren,
    ));
);
thread_local!(
    pub static error_brace_167: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_brace,
    ));
);
thread_local!(
    pub static error_badbrace_168: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_badbrace,
    ));
);
thread_local!(
    pub static error_range_169: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_range,
    ));
);
thread_local!(
    pub static error_space_170: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_space,
    ));
);
thread_local!(
    pub static error_badrepeat_171: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_badrepeat,
    ));
);
thread_local!(
    pub static error_complexity_172: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_complexity,
    ));
);
thread_local!(
    pub static error_stack_173: Value<std_regex_constants_error_type> = Rc::new(RefCell::new(
        std_regex_constants_error_type___cpp2rust_error_stack,
    ));
);
pub fn __cpp2rust_regex_message_174(mut code: std_regex_constants_error_type) -> Ptr<i8> {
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
            __cpp2rust_regex_message_174(code)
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
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_regex_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_ });
    }
}
thread_local!(
    pub static upper_175: Value<u32> = Rc::new(RefCell::new(1_u32));
);
thread_local!(
    pub static lower_176: Value<u32> = Rc::new(RefCell::new(2_u32));
);
thread_local!(
    pub static alpha_177: Value<u32> = Rc::new(RefCell::new(4_u32));
);
thread_local!(
    pub static digit_178: Value<u32> = Rc::new(RefCell::new(8_u32));
);
thread_local!(
    pub static xdigit_179: Value<u32> = Rc::new(RefCell::new(16_u32));
);
thread_local!(
    pub static space_180: Value<u32> = Rc::new(RefCell::new(32_u32));
);
thread_local!(
    pub static print_181: Value<u32> = Rc::new(RefCell::new(64_u32));
);
thread_local!(
    pub static graph_182: Value<u32> = Rc::new(RefCell::new(128_u32));
);
thread_local!(
    pub static cntrl_183: Value<u32> = Rc::new(RefCell::new(256_u32));
);
thread_local!(
    pub static punct_184: Value<u32> = Rc::new(RefCell::new(512_u32));
);
thread_local!(
    pub static alnum_185: Value<u32> = Rc::new(RefCell::new(1024_u32));
);
thread_local!(
    pub static blank_186: Value<u32> = Rc::new(RefCell::new(2048_u32));
);
thread_local!(
    pub static underscore_187: Value<u32> = Rc::new(RefCell::new(4096_u32));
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
            let mut __tmp_101 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_101)) {
                ((__tmp_101) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_101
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_regex_traits_char_ {
    #[offset(0)]
    #[byte_size(8)]
    locale_: std_locale,
}
impl std_regex_traits_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_locale::constructor_1(field_ptr!(this, locale_));
    }
    pub fn length(mut s: Ptr<i8>) -> usize {
        return ({ char_traits_length_188(s) }) as usize;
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
    pub fn imbue(
        this: LvalueRef<Self>,
        __return: Ptr<std_locale>,
        loc: ParameterObject<std_locale>,
    ) {
        let loc = loc.as_pointer();
        let this = this.as_pointer();
        swap(
            ((loc).clone()).bind_lvalue(),
            (field_ptr!(this, locale_)).bind_lvalue(),
        );
        std_locale::constructor_2(__return.clone(), LvalueRef::bind((loc).clone()));
        return;
    }
    pub fn getloc(this: LvalueRef<Const<Self>>, __return: Ptr<std_locale>) {
        let this = this.const_cast();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, locale_)));
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_regex_traits_char_>>) {
        let _a0 = _a0.const_cast();
        std_locale::constructor_2(
            field_ptr!(this, locale_),
            LvalueRef::bind(field_ptr!(_a0, locale_)),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_regex_traits_char_>) {
        let _a0 = _a0.as_pointer();
        std_locale::constructor_2(
            field_ptr!(this, locale_),
            LvalueRef::bind(field_ptr!(_a0, locale_)),
        );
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
            temporary!(__tmp_102: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_103: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_104: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_102,
                    Constructor::construct(
                        __tmp_102.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_103,
                    Constructor::construct(
                        __tmp_103.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(__tmp_104 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_189(
                    __return.clone(),
                    ParameterObject::bind(__tmp_102.as_pointer()),
                    ParameterObject::bind(__tmp_103.as_pointer()),
                    LvalueRef::bind(__tmp_104.as_pointer()),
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
                    let mut __tmp_105 = {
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
                        (*__b0).push(__tmp_105);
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
                    let mut __tmp_106 =
                        { { std___cpp2rust_regex_ctype::to_lower_3(first.read()) } };
                    key.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_106);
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
                    let mut __tmp_107 =
                        { { std___cpp2rust_regex_ctype::narrow_7(first.read(), '\0' as i8) } };
                    name.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_107);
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
                        names_190.with(|rc| rc.borrow()[__idx0].clone())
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
                        more_names_191.with(|rc| rc.borrow()[__idx0].clone())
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
                        last_names_192.with(|rc| rc.borrow()[__idx0].clone())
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
                    let mut __tmp_108 = {
                        {
                            std___cpp2rust_regex_ctype::to_lower_3({
                                std___cpp2rust_regex_ctype::narrow_7(first.read(), '\0' as i8)
                            })
                        }
                    };
                    name.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_108);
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
                        names_193.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .with_c_str(|__s| {
                        (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
                    }) {
                        let mut mask: u32 = {
                            let __idx0 = (i) as usize;
                            masks_194.with(|rc| rc.borrow()[__idx0])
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct std_regex_traits_wchar_t_ {
    #[offset(0)]
    #[byte_size(8)]
    locale_: std_locale,
}
impl std_regex_traits_wchar_t_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_locale::constructor_1(field_ptr!(this, locale_));
    }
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
    pub fn imbue(
        this: LvalueRef<Self>,
        __return: Ptr<std_locale>,
        loc: ParameterObject<std_locale>,
    ) {
        let loc = loc.as_pointer();
        let this = this.as_pointer();
        swap(
            ((loc).clone()).bind_lvalue(),
            (field_ptr!(this, locale_)).bind_lvalue(),
        );
        std_locale::constructor_2(__return.clone(), LvalueRef::bind((loc).clone()));
        return;
    }
    pub fn getloc(this: LvalueRef<Const<Self>>, __return: Ptr<std_locale>) {
        let this = this.const_cast();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, locale_)));
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_regex_traits_wchar_t_>>) {
        let _a0 = _a0.const_cast();
        std_locale::constructor_2(
            field_ptr!(this, locale_),
            LvalueRef::bind(field_ptr!(_a0, locale_)),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_regex_traits_wchar_t_>) {
        let _a0 = _a0.as_pointer();
        std_locale::constructor_2(
            field_ptr!(this, locale_),
            LvalueRef::bind(field_ptr!(_a0, locale_)),
        );
    }
    pub fn transform_5_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_109: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(__return.clone(), (first ).clone() , (last ).clone() , LvalueRef::bind(temporary!(__tmp_109 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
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
                    let mut __tmp_110 = {
                        {
                            std___cpp2rust_regex_ctype::to_lower_3({
                                std___cpp2rust_regex_ctype::narrow_8(first.read(), '\0' as i8)
                            })
                        }
                    };
                    name.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_110);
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
                        names_195.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .with_c_str(|__s| {
                        (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
                    }) {
                        let mut mask: u32 = {
                            let __idx0 = (i) as usize;
                            masks_196.with(|rc| rc.borrow()[__idx0])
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
        CxxVector::construct(field_ptr!(this, range_firsts), ());
        CxxVector::construct(field_ptr!(this, range_lasts), ());
        CxxVector::construct(field_ptr!(this, equivalences), ());
        field!(this, classes).write(0_u32);
        CxxVector::construct(field_ptr!(this, negated_classes), ());
        CxxVector::construct(field_ptr!(this, cache), ());
    }
    pub fn translate(
        this: LvalueRef<Const<Self>>,
        mut c: i8,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> i8 {
        let this = this.const_cast();
        let traits = traits.const_cast();
        if (({
            operator_bitand_145(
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
            operator_bitand_145(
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
            temporary!(__tmp_111: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                symbol.write(
                    (temporary!(__tmp_111, {
                        std_regex_traits_char_::lookup_collatename_7_const_char_ptr(
                            LvalueRef::bind((traits).clone()),
                            __tmp_111.as_pointer(),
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
            temporary!(__tmp_112: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(
                (field_ptr!(this, equivalences)).bind_lvalue(),
                (temporary!(__tmp_112, {
                    std_regex_traits_char_::transform_primary_6_const_char_ptr(
                        LvalueRef::bind((traits).clone()),
                        __tmp_112.as_pointer(),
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
                    operator_bitand_145(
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
            operator_bitand_145(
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
            operator_bitand_145(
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
                temporary!(__tmp_113: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_114: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_113 = Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                    );
                    temporary!(
                        __tmp_114 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                            (text.decay()).to_last()
                        )))
                    );
                    std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , key.clone() , ParameterObject::bind(__tmp_113.as_pointer()) , ParameterObject::bind(__tmp_114.as_pointer()) , )
                }
            });
            return {
                temporary!(__tmp_116: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_117: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_115: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_119: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_120: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_118: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ( ( *temporary!(__tmp_115,   { temporary!(__tmp_116 = Rc::new(RefCell::new(RandomAccessIterator::Vec( from .decay()  ) ))); temporary!(__tmp_117 = Rc::new(RefCell::new(RandomAccessIterator::Vec((from .decay() ).to_last()) ))); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , __tmp_115.as_pointer() , ParameterObject::bind(__tmp_116.as_pointer()) , ParameterObject::bind(__tmp_117.as_pointer()) , ) }   ) .upgrade().deref()  ).compare_chars(( *key.borrow()  ).chars()).is_le() ) && ( ( *key.borrow()  ).compare_chars(( *temporary!(__tmp_118,   { temporary!(__tmp_119 = Rc::new(RefCell::new(RandomAccessIterator::Vec( to .decay()  ) ))); temporary!(__tmp_120 = Rc::new(RefCell::new(RandomAccessIterator::Vec((to .decay() ).to_last()) ))); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , __tmp_118.as_pointer() , ParameterObject::bind(__tmp_119.as_pointer()) , ParameterObject::bind(__tmp_120.as_pointer()) , ) }   ) .upgrade().deref()  ).chars()).is_le() )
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
                temporary!(__tmp_121: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_122: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_121 = Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                    );
                    temporary!(
                        __tmp_122 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                            (text.decay()).to_last()
                        )))
                    );
                    std_regex_traits_char_::transform_primary_6_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , key.clone() , ParameterObject::bind(__tmp_121.as_pointer()) , ParameterObject::bind(__tmp_122.as_pointer()) , )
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
        CxxVector::construct(
            field_ptr!(this, range_firsts),
            ((field_ptr!(_a0, range_firsts)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, range_lasts),
            ((field_ptr!(_a0, range_lasts)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, equivalences),
            ((field_ptr!(_a0, equivalences)).bind_rvalue(),),
        );
        field!(this, classes).write({ (*_a0.upgrade().deref()).classes });
        CxxVector::construct(
            field_ptr!(this, negated_classes),
            ((field_ptr!(_a0, negated_classes)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, cache),
            ((field_ptr!(_a0, cache)).bind_rvalue(),),
        );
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
            operator_bitand_145(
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
            operator_bitand_145(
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
            operator_bitand_145(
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
            operator_bitand_145(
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
                    temporary!(__tmp_123: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(from.clone(), 1_usize , first , LvalueRef::bind(temporary!(__tmp_123 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
                }
            );
            object!(
                to,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |to| {
                    temporary!(__tmp_124: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(to.clone(), 1_usize , last , LvalueRef::bind(temporary!(__tmp_124 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
                }
            );
            object!(
                text,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |text| {
                    temporary!(__tmp_125: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text.clone(), 1_usize , c , LvalueRef::bind(temporary!(__tmp_125 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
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
                temporary!(__tmp_126: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_127: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(__tmp_126, {
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind((traits).clone()),
                            __tmp_126.as_pointer(),
                            {
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(from .as_pointer() ) , )
                            },
                            {
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(from .as_pointer() ) , )
                            },
                        )
                    });
                    operator_le_14(
                        LvalueRef::bind(__tmp_126.as_pointer()),
                        LvalueRef::bind(key.as_pointer()),
                    )
                }) && ({
                    temporary!(__tmp_127, {
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind((traits).clone()),
                            __tmp_127.as_pointer(),
                            {
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(to .as_pointer() ) , )
                            },
                            {
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(to .as_pointer() ) , )
                            },
                        )
                    });
                    operator_le_14(
                        LvalueRef::bind(key.as_pointer()),
                        LvalueRef::bind(__tmp_127.as_pointer()),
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
                    temporary!(__tmp_128: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text.clone(), 1_usize , c , LvalueRef::bind(temporary!(__tmp_128 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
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
                            operator_eq_13(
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
        CxxVector::construct(
            field_ptr!(this, range_firsts),
            ((field_ptr!(_a0, range_firsts)).bind_lvalue_const(),),
        );
        CxxVector::construct(
            field_ptr!(this, range_lasts),
            ((field_ptr!(_a0, range_lasts)).bind_lvalue_const(),),
        );
        CxxVector::construct(
            field_ptr!(this, equivalences),
            ((field_ptr!(_a0, equivalences)).bind_lvalue_const(),),
        );
        field!(this, classes).write(field!(_a0, classes).read());
        CxxVector::construct(
            field_ptr!(this, negated_classes),
            ((field_ptr!(_a0, negated_classes)).bind_lvalue_const(),),
        );
        CxxVector::construct(
            field_ptr!(this, cache),
            ((field_ptr!(_a0, cache)).bind_lvalue_const(),),
        );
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
        CxxVector::construct(
            field_ptr!(this, range_firsts),
            ((field_ptr!(_a0, range_firsts)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, range_lasts),
            ((field_ptr!(_a0, range_lasts)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, equivalences),
            ((field_ptr!(_a0, equivalences)).bind_rvalue(),),
        );
        field!(this, classes).write({ (*_a0.upgrade().deref()).classes });
        CxxVector::construct(
            field_ptr!(this, negated_classes),
            ((field_ptr!(_a0, negated_classes)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, cache),
            ((field_ptr!(_a0, cache)).bind_rvalue(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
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
    #[byte_size(8)]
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
        CxxVector::construct(field_ptr!(this, matchers), ());
        std_regex_traits_char_::constructor_3(
            field_ptr!(this, traits),
            LvalueRef::bind((traits).clone()),
        );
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
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_char__>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, flags).write(field!(_a0, flags).read());
        field!(this, subexpressions).write(field!(_a0, subexpressions).read());
        CxxVector::construct(
            field_ptr!(this, states),
            ((field_ptr!(_a0, states)).bind_lvalue_const(),),
        );
        CxxVector::construct(
            field_ptr!(this, matchers),
            ((field_ptr!(_a0, matchers)).bind_lvalue_const(),),
        );
        std_regex_traits_char_::constructor_3(
            field_ptr!(this, traits),
            LvalueRef::bind(field_ptr!(_a0, traits)),
        );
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
        CxxVector::construct(
            field_ptr!(this, matchers),
            ((field_ptr!(_a0, matchers)).bind_rvalue(),),
        );
        std_regex_traits_char_::constructor_4(
            field_ptr!(this, traits),
            RvalueRef::bind(field_ptr!(_a0, traits)),
        );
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
    #[byte_size(8)]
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
        CxxVector::construct(
            field_ptr!(this, matchers),
            ((field_ptr!(_a0, matchers)).bind_lvalue_const(),),
        );
        std_regex_traits_wchar_t_::constructor_3(
            field_ptr!(this, traits),
            LvalueRef::bind(field_ptr!(_a0, traits)),
        );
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
        CxxVector::construct(
            field_ptr!(this, matchers),
            ((field_ptr!(_a0, matchers)).bind_rvalue(),),
        );
        std_regex_traits_wchar_t_::constructor_4(
            field_ptr!(this, traits),
            RvalueRef::bind(field_ptr!(_a0, traits)),
        );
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
        field!(this, text_).write((*text.upgrade().deref()).clone());
        field!(this, position_).write(0_usize);
        field!(this, flags_).write(flags);
        field!(this, special_).write({
            let mut __bytes =
                ({ std___cpp2rust_regex_scanner_char_::special_characters(flags) }).to_c_bytes();
            __bytes.push(0);
            __bytes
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
        if (({ operator_bitand_145(flags, 16 as std_regex_constants_syntax_option_type) }) as u32)
            != 0_u32
        {
            return Ptr::<i8>::from_string_literal(b"^$\\.*+?()[]{}|");
        }
        if (({ operator_bitand_145(flags, 32 as std_regex_constants_syntax_option_type) }) as u32)
            != 0_u32
        {
            return Ptr::<i8>::from_string_literal(b".[\\*^$");
        }
        if (({ operator_bitand_145(flags, 256 as std_regex_constants_syntax_option_type) }) as u32)
            != 0_u32
        {
            return Ptr::<i8>::from_string_literal(b".[\\*^$\n");
        }
        if (({ operator_bitand_145(flags, 512 as std_regex_constants_syntax_option_type) }) as u32)
            != 0_u32
        {
            return Ptr::<i8>::from_string_literal(b".[\\()*+?{|^$\n");
        }
        return Ptr::<i8>::from_string_literal(b".[\\()*+?{|^$");
    }
    fn is_ecma(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_145(
                field!(this, flags_).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32;
    }
    fn is_basic(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (({
            operator_bitand_145(field!(this, flags_).read(), {
                operator_bitor_146(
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
            operator_bitand_145(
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
            basic_string_assign_197(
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
            operator_bitand_145(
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
            basic_string_assign_197(
                LvalueRef::bind(field_ref!(this, value).as_pointer()),
                1_usize,
                first,
            )
        };
        'loop_: while {
            std___cpp2rust_regex_scanner_char_::next_is_digit(LvalueRef::bind(this.clone()))
        } {
            {
                let mut __tmp_129 = {
                    vec_elem!(
                        this,
                        text_,
                        field!(this, position_).with_mut(|__v| __v.postfix_inc())
                    )
                    .read()
                };
                field!(this, value).with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_129);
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
                        let mut __tmp_130 = {
                            vec_elem!(
                                this,
                                text_,
                                field!(this, position_).with_mut(|__v| __v.postfix_inc())
                            )
                            .read()
                        };
                        field!(this, value).with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(__tmp_130);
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
                basic_string_assign_197(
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
                            let mut __tmp_131 = {
                                vec_elem!(
                                    this,
                                    text_,
                                    field!(this, position_).with_mut(|__v| __v.postfix_inc())
                                )
                                .read()
                            };
                            field!(this, value).with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push(__tmp_131);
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
                let mut __tmp_132 = {
                    vec_elem!(
                        this,
                        text_,
                        field!(this, position_).with_mut(|__v| __v.postfix_inc())
                    )
                    .read()
                };
                field!(this, value).with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_132);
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
                            error_ctype_162.with(|rc| *rc.borrow())
                        } else {
                            error_collate_161.with(|rc| *rc.borrow())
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
        field!(this, text_)
            .write(field!(_a0, text_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, position_).write({ (*_a0.upgrade().deref()).position_ });
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        field!(this, special_)
            .write(field!(_a0, special_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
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
            temporary!(__tmp_133: Value<std_regex_constants_syntax_option_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_133 = Rc::new(RefCell::new({
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags)
                    }))
                );
                make_shared_131(
                    field_ptr!(this, automaton),
                    RvalueRef::bind(__tmp_133.as_pointer()),
                    LvalueRef::bind((traits).clone()),
                )
            }
        };
        field!(this, flags_)
            .write({ std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags) });
        std___cpp2rust_regex_scanner_char_::constructor_1(
            field_ptr!(this, scanner_),
            LvalueRef::bind((text).clone()),
            { std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags) },
        );
        field!(this, value_).write(vec![0]);
        CxxVector::construct(field_ptr!(this, stack_), ());
        CxxVector::construct(field_ptr!(this, open_), ());
        CxxVector::construct(field_ptr!(this, copies_), ());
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
            temporary!(__tmp_134: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_134 = Rc::new(RefCell::new({
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(all.as_pointer()),
                    LvalueRef::bind(__tmp_134.as_pointer()),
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
            operator_bitand_145(flags, {
                operator_bitor_146(
                    {
                        operator_bitor_146(
                            {
                                operator_bitor_146(
                                    {
                                        operator_bitor_146(
                                            {
                                                operator_bitor_146(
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
            return { operator_bitor_146(flags, 16 as std_regex_constants_syntax_option_type) };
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
        field!( { ((*( { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) } ) .upgrade().deref()) . states ).element(   field!(to, end).read() as usize    ) }  , next) .write( id ) ;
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
        field!( { ((*( { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) } ) .upgrade().deref()) . states ).element(   field!(to, end).read() as usize    ) }  , next) .write( field!(s, start).read() ) ;
        field!(to, end).write(field!(s, end).read());
    }
    fn clone(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    ) -> std___cpp2rust_regex_compiler_std_regex_traits_char___sequence {
        let this = this.as_pointer();
        let s = s.const_cast();
        CxxVector::resize_value(
            (field_ptr!(this, copies_)).bind_lvalue(),
            {
                ((*( { std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , automaton) ) , ) } ) .upgrade().deref()) . states ).size()
            },
            -1_i32 as i64,
        );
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
                        let mut __tmp_135 = { ((originals).element(i).read()) as usize };
                        { ((*this.upgrade().deref()).copies_).element(__tmp_135) }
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
                        let mut __tmp_136 = { ((originals).element(i).read()) as usize };
                        { ((*this.upgrade().deref()).copies_).element(__tmp_136) }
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
            temporary!(__tmp_137: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_138: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_137 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                        field_ref!(field_ptr!(this, scanner_), value).decay()
                    )))
                );
                temporary!(
                    __tmp_138 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                        (field_ref!(field_ptr!(this, scanner_), value).decay()).to_last()
                    )))
                );
                basic_string_assign_198(
                    LvalueRef::bind(field_ref!(this, value_).as_pointer()),
                    ParameterObject::bind(__tmp_137.as_pointer()),
                    ParameterObject::bind(__tmp_138.as_pointer()),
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
                temporary!(__tmp_139: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __object = this.clone();
                    temporary!(
                        __tmp_139 = Rc::new(RefCell::new({
                            std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(
                                LvalueRef::bind(this.clone()),
                            )
                        }))
                    );
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(all.as_pointer()),
                        LvalueRef::bind(__tmp_139.as_pointer()),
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
            operator_bitand_145(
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
                        temporary!(__tmp_140: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __object = this.clone();
                            temporary!(
                                __tmp_140 = Rc::new(RefCell::new({
                                    std___cpp2rust_regex_compiler_std_regex_traits_char__::clone(
                                        LvalueRef::bind(this.clone()),
                                        LvalueRef::bind(body.as_pointer()),
                                    )
                                }))
                            );
                            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(all.as_pointer()),
                                LvalueRef::bind(__tmp_140.as_pointer()),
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
                            temporary!(__tmp_141: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                let __object = this.clone();
                                temporary!(__tmp_141, std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_2(__tmp_141.as_pointer(),   { std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat ( LvalueRef::bind(this.clone()) , end , copy . start , is_lazy , ) }   , copy . end ) );
                                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                                    LvalueRef::bind(__object),
                                    LvalueRef::bind(all.as_pointer()),
                                    LvalueRef::bind(__tmp_141.as_pointer()),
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
            temporary!(__tmp_142: Value<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_142 = Rc::new(RefCell::new({
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(all.as_pointer()),
                    LvalueRef::bind(__tmp_142.as_pointer()),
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
                temporary!(__tmp_143: Value<std___cpp2rust_regex_matcher_std_regex_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __object = this.clone();
                    temporary!(
                        __tmp_143,
                        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_1(
                            __tmp_143.as_pointer(),
                            if (({
                                operator_bitand_145(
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
                        LvalueRef::bind(__tmp_143.as_pointer()),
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
            operator_bitand_145(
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
                basic_string_assign_197(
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
                basic_string_assign_197(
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
            operator_bitand_145(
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
        field!(this, flags_).write(field!(_a0, flags_).read());
        field!(this, scanner_).write(field!(_a0, scanner_).cloned());
        field!(this, value_).write(((*_a0.upgrade().deref()).value_).clone());
        CxxVector::construct(
            field_ptr!(this, stack_),
            ((field_ptr!(_a0, stack_)).bind_lvalue_const(),),
        );
        CxxVector::construct(
            field_ptr!(this, open_),
            ((field_ptr!(_a0, open_)).bind_lvalue_const(),),
        );
        CxxVector::construct(
            field_ptr!(this, copies_),
            ((field_ptr!(_a0, copies_)).bind_lvalue_const(),),
        );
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
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        std___cpp2rust_regex_scanner_char_::constructor_4(
            field_ptr!(this, scanner_),
            RvalueRef::bind(field_ptr!(_a0, scanner_)),
        );
        field!(this, value_)
            .write(field!(_a0, value_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        CxxVector::construct(
            field_ptr!(this, stack_),
            ((field_ptr!(_a0, stack_)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, open_),
            ((field_ptr!(_a0, open_)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, copies_),
            ((field_ptr!(_a0, copies_)).bind_rvalue(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_basic_regex_char__std_regex_traits_char__ {
    #[offset(0)]
    flags_: std_regex_constants_syntax_option_type,
    #[offset(8)]
    #[byte_size(8)]
    traits_: std_regex_traits_char_,
    #[offset(16)]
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
        std_regex_traits_char_::constructor_1(field_ptr!(this, traits_));
        field!(this, automaton_).write(
            <std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>::default(),
        );
        {
            temporary!(__tmp_144: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_144 = Rc::new(RefCell::new({
                        let mut __bytes = (s).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                std_basic_regex_char__std_regex_traits_char__::compile(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(__tmp_144.as_pointer()),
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
        std_regex_traits_char_::constructor_3(
            field_ptr!(this, traits_),
            LvalueRef::bind(field_ptr!(other, traits_)),
        );
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(
            field_ptr!(this, automaton_),
            LvalueRef::bind(field_ptr!(other, automaton_)),
        );
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_regex_char__std_regex_traits_char__>,
    ) {
        let other = other.as_pointer();
        field!(this, flags_).write({ (*other.upgrade().deref()).flags_ });
        std_regex_traits_char_::constructor_4(
            field_ptr!(this, traits_),
            RvalueRef::bind(field_ptr!(other, traits_)),
        );
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(
            field_ptr!(this, automaton_),
            RvalueRef::bind(field_ptr!(other, automaton_)),
        );
    }
    pub fn assign_16(
        this: LvalueRef<Self>,
        mut s: Ptr<i8>,
        mut flags: std_regex_constants_syntax_option_type,
    ) -> LvalueRef<std_basic_regex_char__std_regex_traits_char__> {
        let this = this.as_pointer();
        {
            temporary!(__tmp_145: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_145 = Rc::new(RefCell::new({
                        let mut __bytes = (s).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                std_basic_regex_char__std_regex_traits_char__::compile(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(__tmp_145.as_pointer()),
                    flags,
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn imbue(
        this: LvalueRef<Self>,
        __return: Ptr<std_locale>,
        loc: ParameterObject<std_locale>,
    ) {
        let loc = loc.as_pointer();
        let this = this.as_pointer();
        {
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::reset(
                LvalueRef::bind(field_ptr!(this, automaton_)),
            )
        };
        {
            temporary!(__tmp_146: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, traits_);
                temporary!(
                    __tmp_146,
                    std_locale::constructor_2(
                        __tmp_146.as_pointer(),
                        LvalueRef::bind((loc).clone())
                    )
                );
                std_regex_traits_char_::imbue(
                    LvalueRef::bind(__object),
                    __return.clone(),
                    ParameterObject::bind(__tmp_146.as_pointer()),
                )
            }
        };
        return;
    }
    pub fn getloc(this: LvalueRef<Const<Self>>, __return: Ptr<std_locale>) {
        let this = this.const_cast();
        {
            std_regex_traits_char_::getloc(
                LvalueRef::bind(field_ptr!(this, traits_)),
                __return.clone(),
            )
        };
        return;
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
#[byte_size(32)]
pub struct std_basic_regex_wchar_t__std_regex_traits_wchar_t__ {
    #[offset(0)]
    flags_: std_regex_constants_syntax_option_type,
    #[offset(8)]
    #[byte_size(8)]
    traits_: std_regex_traits_wchar_t_,
    #[offset(16)]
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
        std_regex_traits_wchar_t_::constructor_3(
            field_ptr!(this, traits_),
            LvalueRef::bind(field_ptr!(other, traits_)),
        );
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(
            field_ptr!(this, automaton_),
            LvalueRef::bind(field_ptr!(other, automaton_)),
        );
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>,
    ) {
        let other = other.as_pointer();
        field!(this, flags_).write({ (*other.upgrade().deref()).flags_ });
        std_regex_traits_wchar_t_::constructor_4(
            field_ptr!(this, traits_),
            RvalueRef::bind(field_ptr!(other, traits_)),
        );
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(
            field_ptr!(this, automaton_),
            RvalueRef::bind(field_ptr!(other, automaton_)),
        );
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
}
pub fn __cpp2rust_regex_run_221(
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
        operator_eq_132(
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
                        next_222(
                            (first).clone(),
                            field!({ ((*executor.borrow()).results).element(i) }, first).read()
                                as isize,
                        )
                    };
                    match_.second = {
                        next_222(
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
pub fn __cpp2rust_regex_run_223(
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
        operator_eq_133(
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
                        next_224(
                            (first).clone(),
                            field!({ ((*executor.borrow()).results).element(i) }, first).read()
                                as isize,
                        )
                    };
                    match_.second = {
                        next_224(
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
pub fn __cpp2rust_regex_run_225(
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
        operator_eq_132(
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
    object!(executor,  std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  , |executor| { temporary!(__tmp_147: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_148: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::constructor_1(executor.clone(), ParameterObject::bind(temporary!(__tmp_147, Constructor::construct( __tmp_147.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_148, Constructor::construct( __tmp_148.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )) , LvalueRef::bind((automaton ).clone() ), flags )  });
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
            temporary!(__tmp_149: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_150: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_149,
                    Constructor::construct(
                        __tmp_149.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_150,
                    Constructor::construct(
                        __tmp_150.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind((results ).clone()) , ParameterObject::bind(__tmp_149.as_pointer()) , ParameterObject::bind(__tmp_150.as_pointer()) , 0_usize , )
            }
        };
        return false;
    }
    {
        temporary!(__tmp_151: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_152: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_151,
                Constructor::construct(
                    __tmp_151.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_152,
                Constructor::construct(
                    __tmp_152.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind((results ).clone()) , ParameterObject::bind(__tmp_151.as_pointer()) , ParameterObject::bind(__tmp_152.as_pointer()) , field!(automaton, subexpressions).read() , )
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < { field!(automaton, subexpressions).read() } {
            'for_body: {
                if field!({ ((*executor.borrow()).results).element(i) }, matched).read() {
                    object!(match_, std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1());
                    {
                        temporary!(__tmp_154: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_153: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        MoveAssignable::move_assign(
                            (field_ptr!(match_.as_pointer(), first)).bind_lvalue(),
                            (temporary!(__tmp_153, {
                                temporary!(
                                    __tmp_154,
                                    Constructor::construct(
                                        __tmp_154.as_pointer(),
                                        (((first).clone()).bind_lvalue_const(),)
                                    )
                                );
                                next_226(
                                    __tmp_153.as_pointer(),
                                    ParameterObject::bind(__tmp_154.as_pointer()),
                                    field!({ ((*executor.borrow()).results).element(i) }, first)
                                        .read() as isize,
                                )
                            }))
                            .bind_rvalue(),
                        )
                        .as_pointer()
                    };
                    {
                        temporary!(__tmp_156: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_155: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        MoveAssignable::move_assign(
                            (field_ptr!(match_.as_pointer(), second)).bind_lvalue(),
                            (temporary!(__tmp_155, {
                                temporary!(
                                    __tmp_156,
                                    Constructor::construct(
                                        __tmp_156.as_pointer(),
                                        (((first).clone()).bind_lvalue_const(),)
                                    )
                                );
                                next_226(
                                    __tmp_155.as_pointer(),
                                    ParameterObject::bind(__tmp_156.as_pointer()),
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
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, ready_).write(false);
        field!(this, begin_).write(Ptr::<i8>::null());
        CxxVector::construct(field_ptr!(this, matches_), ());
        field!(this, prefix_).write(<std_sub_match_const_char_ptr_>::default());
        field!(this, suffix_).write(<std_sub_match_const_char_ptr_>::default());
        field!(this, unmatched_).write(<std_sub_match_const_char_ptr_>::default());
    }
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
impl std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ { pub fn operator_index ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >> { let this = this.const_cast(); return LvalueRef ::bind ( if   i < ((*this .upgrade().deref()) . matches_ ).size()   {    { ((*this .upgrade().deref()) . matches_ ).element( i  ) }    } else {   field_ptr!(this , unmatched_)   } ) ;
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
field!(this, prefix_).write({ (*_a0.upgrade().deref()) . prefix_ .clone() } ); field!(this, suffix_).write({ (*_a0.upgrade().deref()) . suffix_ .clone() } ); field!(this, unmatched_).write({ (*_a0.upgrade().deref()) . unmatched_ .clone() } ); } }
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
        CxxVector::construct(
            field_ptr!(this, results),
            (field!(automaton, subexpressions).read(),),
        );
        field!(this, automaton_).write((automaton).clone());
        field!(this, first_).write((first).clone());
        field!(this, text_).write(vec![0]);
        field!(this, begin_).write(0_i64);
        field!(this, end_).write(({ distance_227((first).clone(), (last).clone()) }) as i64);
        field!(this, current_).write(0_i64);
        CxxVector::construct(
            field_ptr!(this, captures_),
            (field!(automaton, subexpressions).read(),),
        );
        field!(this, flags_).write(flags);
        field!(this, whole_).write(false);
        field!(this, found_).write(false);
        field!(this, longest_).write(-1_i32 as i64);
        CxxVector::construct(
            field_ptr!(this, repeat_position_),
            ({ ((*automaton.upgrade().deref()).states).size() },),
        );
        CxxVector::construct(
            field_ptr!(this, repeat_count_),
            ({ ((*automaton.upgrade().deref()).states).size() },),
        );
        CxxVector::construct(field_ptr!(this, frames_), ());
        if (({ operator_bitand_156(flags, 128 as std_regex_constants_match_flag_type) }) as u32)
            != 0_u32
        {
            operator_bitand_assign_159(LvalueRef::bind(field_ptr!(this, flags_)), {
                operator_bitnot_158({
                    operator_bitor_157(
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
            operator_bitand_156(
                field!(this, flags_).read(),
                64 as std_regex_constants_match_flag_type,
            )
        }) as u32)
            != 0_u32
        {
            return false;
        }
        operator_bitor_assign_160(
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
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        first
                    )
                    .write(field!(this, current_).read());
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_end => {
                    {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_end ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second).read() , 0 , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , matched).read() , )
                    };
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        second
                    )
                    .write(field!(this, current_).read());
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
            match { field!(last, kind).read()  } { __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat  => { ({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, position).read() ) ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, count).read() ) ;
return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat  => { return if ( ! ( field!(this , found_).read() ) ) && (   { std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::may_repeat ( LvalueRef::bind(this.clone()) , field!(last, id).read() , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat , ) }   ) { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , alt).read() } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat  => { ({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, position).read() ) ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, count).read() ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative  => { if   ( (   { operator_bitand_145 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
} ( { std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge , field!(last, id).read() , 0_i64 , 0 , field!(this , found_).read() , ) } ) ;
field!(this , found_) .write( false ) ;
return field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge  => { field!(this , found_) .write( ( field!(this , found_).read() ) || ( field!(last, flag).read() ) ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin  => { field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , first) .write( field!(last, position).read() ) ;
return   - 1_i32 as i64   ;
}, _ => { field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , second) .write( field!(last, position).read() ) ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , matched) .write( field!(last, flag).read() ) ;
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
        ({ ((*this.upgrade().deref()).repeat_position_).element(id as usize) })
            .write(field!(this, current_).read());
        ({ ((*this.upgrade().deref()).repeat_count_).element(id as usize) }).write(if moved {
            1
        } else {
            count + 1
        });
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
            operator_bitand_145(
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
                    operator_bitand_156(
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
            operator_bitand_145(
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
            CxxVector::construct(
                repeat_position.clone(),
                ({ ((*this.upgrade().deref()).repeat_position_).size() },),
            )
        });
        object!(repeat_count, CxxVector<i32>, |repeat_count| {
            CxxVector::construct(
                repeat_count.clone(),
                ({ ((*this.upgrade().deref()).repeat_count_).size() },),
            )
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
            operator_bitand_145(
                field!(field!(this, automaton_).cloned(), flags).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32)
            && ((({
                operator_bitand_145(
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
                operator_bitand_156(
                    field!(this, flags_).read(),
                    1 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32
            {
                return false;
            }
            if (({
                operator_bitand_156(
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
                operator_bitand_156(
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
                operator_bitand_156(
                    field!(this, flags_).read(),
                    4 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32))
            || ((field!(this, current_).read() == field!(this, end_).read())
                && ((({
                    operator_bitand_156(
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
                operator_bitand_156(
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
        field!(this, automaton_).write(({ (*_a0.upgrade().deref()).automaton_.clone() }).clone());
        field!(this, first_).write({ (*_a0.upgrade().deref()).first_.clone() });
        field!(this, text_)
            .write(field!(_a0, text_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, begin_).write({ (*_a0.upgrade().deref()).begin_ });
        field!(this, end_).write({ (*_a0.upgrade().deref()).end_ });
        field!(this, current_).write({ (*_a0.upgrade().deref()).current_ });
        CxxVector::construct(
            field_ptr!(this, captures_),
            ((field_ptr!(_a0, captures_)).bind_rvalue(),),
        );
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        field!(this, whole_).write({ (*_a0.upgrade().deref()).whole_ });
        field!(this, found_).write({ (*_a0.upgrade().deref()).found_ });
        field!(this, longest_).write({ (*_a0.upgrade().deref()).longest_ });
        CxxVector::construct(
            field_ptr!(this, repeat_position_),
            ((field_ptr!(_a0, repeat_position_)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, repeat_count_),
            ((field_ptr!(_a0, repeat_count_)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, frames_),
            ((field_ptr!(_a0, frames_)).bind_rvalue(),),
        );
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
        CxxVector::construct(
            field_ptr!(this, results),
            (field!(automaton, subexpressions).read(),),
        );
        field!(this, automaton_).write((automaton).clone());
        field!(this, first_).write((first).clone());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            field_ptr!(this, text_),
        );
        field!(this, begin_).write(0_i64);
        field!(this, end_).write(({ distance_228((first).clone(), (last).clone()) }) as i64);
        field!(this, current_).write(0_i64);
        CxxVector::construct(
            field_ptr!(this, captures_),
            (field!(automaton, subexpressions).read(),),
        );
        field!(this, flags_).write(flags);
        field!(this, whole_).write(false);
        field!(this, found_).write(false);
        field!(this, longest_).write(-1_i32 as i64);
        CxxVector::construct(
            field_ptr!(this, repeat_position_),
            ({ ((*automaton.upgrade().deref()).states).size() },),
        );
        CxxVector::construct(
            field_ptr!(this, repeat_count_),
            ({ ((*automaton.upgrade().deref()).states).size() },),
        );
        CxxVector::construct(field_ptr!(this, frames_), ());
        if (({ operator_bitand_156(flags, 128 as std_regex_constants_match_flag_type) }) as u32)
            != 0_u32
        {
            operator_bitand_assign_159(LvalueRef::bind(field_ptr!(this, flags_)), {
                operator_bitnot_158({
                    operator_bitor_157(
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
            operator_bitand_156(
                field!(this, flags_).read(),
                64 as std_regex_constants_match_flag_type,
            )
        }) as u32)
            != 0_u32
        {
            return false;
        }
        operator_bitor_assign_160(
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
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        first
                    )
                    .write(field!(this, current_).read());
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_end => {
                    {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_end ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second).read() , 0 , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , matched).read() , )
                    };
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        second
                    )
                    .write(field!(this, current_).read());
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
            match { field!(last, kind).read()  } { __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat  => { ({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, position).read() ) ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, count).read() ) ;
return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat  => { return if ( ! ( field!(this , found_).read() ) ) && (   { std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::may_repeat ( LvalueRef::bind(this.clone()) , field!(last, id).read() , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat , ) }   ) { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , alt).read() } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat  => { ({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, position).read() ) ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, count).read() ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative  => { if   ( (   { operator_bitand_145 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
} ( { std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge , field!(last, id).read() , 0_i64 , 0 , field!(this , found_).read() , ) } ) ;
field!(this , found_) .write( false ) ;
return field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge  => { field!(this , found_) .write( ( field!(this , found_).read() ) || ( field!(last, flag).read() ) ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin  => { field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , first) .write( field!(last, position).read() ) ;
return   - 1_i32 as i64   ;
}, _ => { field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , second) .write( field!(last, position).read() ) ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , matched) .write( field!(last, flag).read() ) ;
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
        ({ ((*this.upgrade().deref()).repeat_position_).element(id as usize) })
            .write(field!(this, current_).read());
        ({ ((*this.upgrade().deref()).repeat_count_).element(id as usize) }).write(if moved {
            1
        } else {
            count + 1
        });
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
            operator_bitand_145(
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
                    operator_bitand_156(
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
            operator_bitand_145(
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
            CxxVector::construct(
                repeat_position.clone(),
                ({ ((*this.upgrade().deref()).repeat_position_).size() },),
            )
        });
        object!(repeat_count, CxxVector<i32>, |repeat_count| {
            CxxVector::construct(
                repeat_count.clone(),
                ({ ((*this.upgrade().deref()).repeat_count_).size() },),
            )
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
            operator_bitand_145(
                field!(field!(this, automaton_).cloned(), flags).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32)
            && ((({
                operator_bitand_145(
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
                operator_bitand_156(
                    field!(this, flags_).read(),
                    1 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32
            {
                return false;
            }
            if (({
                operator_bitand_156(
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
                operator_bitand_156(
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
                operator_bitand_156(
                    field!(this, flags_).read(),
                    4 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32))
            || ((field!(this, current_).read() == field!(this, end_).read())
                && ((({
                    operator_bitand_156(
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
                operator_bitand_156(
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
        field!(this, automaton_).write((field!(_a0, automaton_).cloned()).clone());
        field!(this, first_).write(field!(_a0, first_).cloned());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            field_ptr!(this, text_),
            LvalueRef::bind(field_ptr!(_a0, text_)),
        );
        field!(this, begin_).write(field!(_a0, begin_).read());
        field!(this, end_).write(field!(_a0, end_).read());
        field!(this, current_).write(field!(_a0, current_).read());
        CxxVector::construct(
            field_ptr!(this, captures_),
            ((field_ptr!(_a0, captures_)).bind_lvalue_const(),),
        );
        field!(this, flags_).write(field!(_a0, flags_).read());
        field!(this, whole_).write(field!(_a0, whole_).read());
        field!(this, found_).write(field!(_a0, found_).read());
        field!(this, longest_).write(field!(_a0, longest_).read());
        CxxVector::construct(
            field_ptr!(this, repeat_position_),
            ((field_ptr!(_a0, repeat_position_)).bind_lvalue_const(),),
        );
        CxxVector::construct(
            field_ptr!(this, repeat_count_),
            ((field_ptr!(_a0, repeat_count_)).bind_lvalue_const(),),
        );
        CxxVector::construct(
            field_ptr!(this, frames_),
            ((field_ptr!(_a0, frames_)).bind_lvalue_const(),),
        );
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
        field!(this, automaton_).write(({ (*_a0.upgrade().deref()).automaton_.clone() }).clone());
        field!(this, first_).write({ (*_a0.upgrade().deref()).first_.clone() });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            field_ptr!(this, text_),
            RvalueRef::bind(field_ptr!(_a0, text_)),
        );
        field!(this, begin_).write({ (*_a0.upgrade().deref()).begin_ });
        field!(this, end_).write({ (*_a0.upgrade().deref()).end_ });
        field!(this, current_).write({ (*_a0.upgrade().deref()).current_ });
        CxxVector::construct(
            field_ptr!(this, captures_),
            ((field_ptr!(_a0, captures_)).bind_rvalue(),),
        );
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        field!(this, whole_).write({ (*_a0.upgrade().deref()).whole_ });
        field!(this, found_).write({ (*_a0.upgrade().deref()).found_ });
        field!(this, longest_).write({ (*_a0.upgrade().deref()).longest_ });
        CxxVector::construct(
            field_ptr!(this, repeat_position_),
            ((field_ptr!(_a0, repeat_position_)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, repeat_count_),
            ((field_ptr!(_a0, repeat_count_)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, frames_),
            ((field_ptr!(_a0, frames_)).bind_rvalue(),),
        );
    }
}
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
impl std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ { pub  fn constructor_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<i8> >, last: ParameterObject<RandomAccessIterator<i8> >, automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_char__ >>, mut flags: std_regex_constants_match_flag_type , ) { let first = first.as_pointer(); let last = last.as_pointer(); let automaton = automaton.const_cast(); CxxVector::construct( field_ptr!(this, results) , ( field!(automaton, subexpressions).read()  ,)) ;
field!(this, automaton_).write((automaton ).clone() ); Constructor::construct( field_ptr!(this, first_) , (((first ).clone()).bind_lvalue_const(),)) ;
field!(this, text_).write(vec![0] ); field!(this, begin_).write(0_i64 ); { temporary!(__tmp_157: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_158: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));field!(this, end_).write(  ( { temporary!(__tmp_157, Constructor::construct( __tmp_157.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_158, Constructor::construct( __tmp_158.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) ); distance_229 ( ParameterObject::bind(__tmp_157.as_pointer()) , ParameterObject::bind(__tmp_158.as_pointer()) , ) } ) as i64   ); } field!(this, current_).write(0_i64 ); CxxVector::construct( field_ptr!(this, captures_) , ( field!(automaton, subexpressions).read()  ,)) ;
field!(this, flags_).write(flags ); field!(this, whole_).write(false ); field!(this, found_).write(false ); field!(this, longest_).write(  - 1_i32 as i64   ); CxxVector::construct( field_ptr!(this, repeat_position_) , ( { ((*automaton.upgrade().deref()) . states ).size()  } ,)) ;
CxxVector::construct( field_ptr!(this, repeat_count_) , ( { ((*automaton.upgrade().deref()) . states ).size()  } ,)) ;
CxxVector::construct( field_ptr!(this, frames_) , ()) ;
if   ( (   { operator_bitand_156 ( flags ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   { operator_bitand_assign_159 ( LvalueRef ::bind ( field_ptr!(this , flags_) ) ,   { operator_bitnot_158 (     { operator_bitor_157 (  1 as std_regex_constants_match_flag_type   ,  4 as std_regex_constants_match_flag_type   , ) }     , ) }   , ) ;
} { temporary!(__tmp_159: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_159, Constructor::construct( __tmp_159.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) ); std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::load_4 ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_159.as_pointer()) , RandomAccessIteratorTag , ) }   } ;
} pub fn match_ ( this: LvalueRef<Self> , ) -> bool { let this = this.as_pointer(); field!(this , whole_) .write( true ) ;
return   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this.clone()) , 0_i64 , ) }   ;
} pub fn search ( this: LvalueRef<Self> , ) -> bool { let this = this.as_pointer(); if   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this.clone()) , 0_i64 , ) }   { return true ;
} if   ( (   { operator_bitand_156 ( field!(this , flags_).read() ,  64 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   { return false ;
} operator_bitor_assign_160 ( LvalueRef ::bind ( field_ptr!(this , flags_) ) ,  128 as std_regex_constants_match_flag_type   , ) ;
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
field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , first) .write( field!(this , current_).read() ) ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_subexpr_end  => {   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_end ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second).read() , 0 , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , matched).read() , ) }   ;
field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second) .write( field!(this , current_).read() ) ;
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
panic!("ub: non-void function does not return a value") } fn resume ( this: LvalueRef<Self> , last: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >>, ) -> i64 { let this = this.as_pointer(); let last = last.const_cast(); 'switch: { match { field!(last, kind).read()  } { __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat  => { ({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, position).read() ) ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, count).read() ) ;
return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat  => { return if ( ! ( field!(this , found_).read() ) ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::may_repeat ( LvalueRef::bind(this.clone()) , field!(last, id).read() , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat , ) }   ) { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , alt).read() } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat  => { ({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, position).read() ) ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( field!(last, count).read() ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative  => { if   ( (   { operator_bitand_145 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
} ( { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge , field!(last, id).read() , 0_i64 , 0 , field!(this , found_).read() , ) } ) ;
field!(this , found_) .write( false ) ;
return field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge  => { field!(this , found_) .write( ( field!(this , found_).read() ) || ( field!(last, flag).read() ) ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin  => { field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , first) .write( field!(last, position).read() ) ;
return   - 1_i32 as i64   ;
}, _ => { field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , second) .write( field!(last, position).read() ) ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , matched) .write( field!(last, flag).read() ) ;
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
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   id as usize    ) }) .write( field!(this , current_).read() ) ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   id as usize    ) }) .write( if moved { 1 } else {   count + 1   } ) ;
return true ;
} fn match_back_reference ( this: LvalueRef<Self> , group: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >>, ) -> bool { let this = this.as_pointer(); let group = group.const_cast(); if ! ( field!(group, matched).read() ) { return false ;
} let mut length : i64 =  { field!(group, second).read()  } - { field!(group, first).read()  }  ;
;
;
if   length > ( field!(this , end_).read() - field!(this , current_).read() )   { return false ;
} let mut icase : bool =   ( (   { operator_bitand_145 ( field!(field!(this , automaton_).cloned(), flags).read() ,  1 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   ;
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
} fn accept ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if (   ( field!(this , whole_).read() ) && (   field!(this , current_).read() != field!(this , end_).read()   )   ) || (   (   field!(this , current_).read() == field!(this , begin_).read()   ) && (   ( (   { operator_bitand_156 ( field!(this , flags_).read() ,  32 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) { ;
return ;
;
} field!(this , found_) .write( true ) ;
if   ( (   { operator_bitand_145 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { CopyAssignable::copy_assign((field_ptr!(this , results) ).bind_lvalue(), (field_ptr!(this , captures_) ).bind_lvalue_const()).as_pointer() ;
} else if   field!(this , longest_).read() < field!(this , current_).read()   { field!(this , longest_) .write( field!(this , current_).read() ) ;
CopyAssignable::copy_assign((field_ptr!(this , results) ).bind_lvalue(), (field_ptr!(this , captures_) ).bind_lvalue_const()).as_pointer() ;
} } fn look_ahead ( this: LvalueRef<Self> , mut start : i64 , ) -> bool { let this = this.as_pointer(); object!(results_before,  CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  , |results_before| CxxVector::construct( results_before.clone() , ((field_ptr!(this , results) ).bind_lvalue_const(),)) ); ;
;
object!(captures_before,  CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  , |captures_before| CxxVector::construct( captures_before.clone() , ((field_ptr!(this , captures_) ).bind_lvalue_const(),)) ); ;
;
object!(repeat_position,  CxxVector<i64>  , |repeat_position| CxxVector::construct( repeat_position.clone() , ( { ((*this .upgrade().deref()) . repeat_position_ ).size()  } ,)) ); ;
;
object!(repeat_count,  CxxVector<i32>  , |repeat_count| CxxVector::construct( repeat_count.clone() , ( { ((*this .upgrade().deref()) . repeat_count_ ).size()  } ,)) ); ;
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
} fn is_multiline ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return (   ( (   { operator_bitand_145 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   ) && (   ( (   { operator_bitand_145 ( field!(field!(this , automaton_).cloned(), flags).read() ,  2048 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   ) ;
} fn ends_line ( mut c : i8 , ) -> bool { return (   ( c as i32 ) == ( ( '\n' as i8 ) as i32 )   ) || (   ( c as i32 ) == ( ( '\r' as i8 ) as i32 )   ) ;
} fn at_line_begin ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); if   field!(this , current_).read() == field!(this , begin_).read()   { if   ( (   { operator_bitand_156 ( field!(this , flags_).read() ,  1 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   { return false ;
} if   ( (   { operator_bitand_156 ( field!(this , flags_).read() ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) == 0_u32   { return true ;
} } return (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this.clone()) , ) }   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this.clone()) , ) }   , ) }   ) ;
} fn at_line_end ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); if   field!(this , current_).read() == field!(this , end_).read()   { return   ( (   { operator_bitand_156 ( field!(this , flags_).read() ,  2 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) == 0_u32   ;
} return (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this.clone()) , ) }   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this.clone()) , field!(this , current_).read() , ) }   , ) }   ) ;
} fn is_word ( this: LvalueRef<Const<Self>> , mut c : i8 , ) -> bool { let this = this.const_cast(); let name : Value<Box<[ i8 ]> > = Rc::new(RefCell::new(Box::<[_]>::from( [   ( 'w' as i8 ) as i8   , ] ) )) ;
;
;
return   { std_regex_traits_char_::isctype ( LvalueRef::bind(field_ptr!(field!(this , automaton_).cloned() , traits) ) , c ,   { std_regex_traits_char_::lookup_classname_8_const_char_ptr ( LvalueRef::bind(field_ptr!(field!(this , automaton_).cloned() , traits) ) , name .decay() , name .decay() . offset ( ( 1 ) as isize ) , false , ) }   , ) }   ;
} fn at_word_boundary ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); if (   (   field!(this , current_).read() == field!(this , begin_).read()   ) && (   ( (   { operator_bitand_156 ( field!(this , flags_).read() ,  4 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) || (   (   field!(this , current_).read() == field!(this , end_).read()   ) && (   ( (   { operator_bitand_156 ( field!(this , flags_).read() ,  8 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) { return false ;
} let mut left : bool = (   (   field!(this , current_).read() != field!(this , begin_).read()   ) || (   ( (   { operator_bitand_156 ( field!(this , flags_).read() ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this.clone()) , ) }   , ) }   ) ;
;
;
let mut right : bool = (   field!(this , current_).read() != field!(this , end_).read()   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this.clone()) , field!(this , current_).read() , ) }   , ) }   ) ;
;
;
return   ( left as i32 ) != ( right as i32 )   ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct( field_ptr!(this, results) , ((field_ptr!(_a0 , results) ).bind_rvalue(),)) ;
field!(this, automaton_).write(({ (*_a0.upgrade().deref()) . automaton_ .clone() } ).clone() ); Constructor::construct( field_ptr!(this, first_) , ((field_ptr!(_a0 , first_) ).bind_rvalue(),)) ;
field!(this, text_).write(field!(_a0, text_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); field!(this, begin_).write({ (*_a0.upgrade().deref()) . begin_  } ); field!(this, end_).write({ (*_a0.upgrade().deref()) . end_  } ); field!(this, current_).write({ (*_a0.upgrade().deref()) . current_  } ); CxxVector::construct( field_ptr!(this, captures_) , ((field_ptr!(_a0 , captures_) ).bind_rvalue(),)) ;
field!(this, flags_).write({ (*_a0.upgrade().deref()) . flags_  } ); field!(this, whole_).write({ (*_a0.upgrade().deref()) . whole_  } ); field!(this, found_).write({ (*_a0.upgrade().deref()) . found_  } ); field!(this, longest_).write({ (*_a0.upgrade().deref()) . longest_  } ); CxxVector::construct( field_ptr!(this, repeat_position_) , ((field_ptr!(_a0 , repeat_position_) ).bind_rvalue(),)) ;
CxxVector::construct( field_ptr!(this, repeat_count_) , ((field_ptr!(_a0 , repeat_count_) ).bind_rvalue(),)) ;
CxxVector::construct( field_ptr!(this, frames_) , ((field_ptr!(_a0 , frames_) ).bind_rvalue(),)) ;
} }
pub fn regex_match_230(
    mut s: Ptr<i8>,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let re = re.const_cast();
    object!(results, std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::constructor_1());
    return {
        __cpp2rust_regex_run_221(
            (s).clone(),
            s.offset(({ std_regex_traits_char_::length((s).clone()) }) as isize),
            LvalueRef::bind(results.as_pointer()),
            LvalueRef::bind((re).clone()),
            flags,
            true,
        )
    };
}
thread_local!(
    static names_190: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    static more_names_191: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"left-square-bracket"),
        Ptr::<i8>::from_string_literal(b"backslash"),
        Ptr::<i8>::from_string_literal(b"right-square-bracket"),
        Ptr::<i8>::from_string_literal(b"circumflex"),
        Ptr::<i8>::from_string_literal(b"underscore"),
        Ptr::<i8>::from_string_literal(b"grave-accent"),
    ])));
);
thread_local!(
    static last_names_192: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"left-curly-bracket"),
        Ptr::<i8>::from_string_literal(b"vertical-line"),
        Ptr::<i8>::from_string_literal(b"right-curly-bracket"),
        Ptr::<i8>::from_string_literal(b"tilde"),
        Ptr::<i8>::from_string_literal(b"DEL"),
    ])));
);
thread_local!(
    static names_193: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    static masks_194: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    static names_195: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    static masks_196: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        re,
        std_basic_regex_char__std_regex_traits_char__::constructor_2(
            Ptr::<i8>::from_string_literal(b"a+"),
            16 as std_regex_constants_syntax_option_type
        )
    );
    object!(old, std_locale, |old| {
        temporary!(__tmp_160: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = re.as_pointer();
            temporary!(
                __tmp_160,
                std_locale::constructor_2(
                    __tmp_160.as_pointer(),
                    LvalueRef::bind(({ std_locale::classic() }).const_cast())
                )
            );
            std_basic_regex_char__std_regex_traits_char__::imbue(
                LvalueRef::bind(__object),
                old.clone(),
                ParameterObject::bind(__tmp_160.as_pointer()),
            )
        }
    });
    {
        temporary!(__tmp_161: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_162: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        operator_shl_127(
            LvalueRef::bind(
                ({
                    std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                        LvalueRef::bind(
                            ({
                                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                                    LvalueRef::bind(cout_130.with(|v| v.as_pointer())),
                                    {
                                        let __object = old.as_pointer();
                                        temporary!(
                                            __tmp_161,
                                            std_locale::constructor_1(__tmp_161.as_pointer())
                                        );
                                        std_locale::operator_eq(
                                            LvalueRef::bind(__object),
                                            LvalueRef::bind(__tmp_161.as_pointer()),
                                        )
                                    },
                                )
                            })
                            .as_pointer(),
                        ),
                        {
                            std_locale::operator_eq(
                                LvalueRef::bind(temporary!(__tmp_162, {
                                    std_basic_regex_char__std_regex_traits_char__::getloc(
                                        LvalueRef::bind(re.as_pointer()),
                                        __tmp_162.as_pointer(),
                                    )
                                })),
                                LvalueRef::bind(({ std_locale::classic() }).const_cast()),
                            )
                        },
                    )
                })
                .as_pointer(),
            ),
            '\n' as i8,
        )
    };
    {
        std_basic_regex_char__std_regex_traits_char__::assign_16(
            LvalueRef::bind(re.as_pointer()),
            Ptr::<i8>::from_string_literal(b"b+"),
            16 as std_regex_constants_syntax_option_type,
        )
    };
    operator_shl_127(
        LvalueRef::bind(
            ({
                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(
                        ({
                            std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                                LvalueRef::bind(cout_130.with(|v| v.as_pointer())),
                                {
                                    regex_match_230(
                                        Ptr::<i8>::from_string_literal(b"bbb"),
                                        LvalueRef::bind(re.as_pointer()),
                                        0 as std_regex_constants_match_flag_type,
                                    )
                                },
                            )
                        })
                        .as_pointer(),
                    ),
                    {
                        regex_match_230(
                            Ptr::<i8>::from_string_literal(b"aaa"),
                            LvalueRef::bind(re.as_pointer()),
                            0 as std_regex_constants_match_flag_type,
                        )
                    },
                )
            })
            .as_pointer(),
        ),
        '\n' as i8,
    );
    object!(t, std_regex_traits_wchar_t_::constructor_1());
    {
        temporary!(__tmp_164: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_163: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_163, {
                let __object = t.as_pointer();
                temporary!(__tmp_164, std_locale::constructor_1(__tmp_164.as_pointer()));
                std_regex_traits_wchar_t_::imbue(
                    LvalueRef::bind(__object),
                    __tmp_163.as_pointer(),
                    ParameterObject::bind(__tmp_164.as_pointer()),
                )
            });
        }
    };
    {
        temporary!(__tmp_165: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_166: Value<std_locale > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        operator_shl_127(
            LvalueRef::bind(
                ({
                    std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                        LvalueRef::bind(cout_130.with(|v| v.as_pointer())),
                        {
                            let __object = temporary!(__tmp_165, {
                                std_regex_traits_wchar_t_::getloc(
                                    LvalueRef::bind(t.as_pointer()),
                                    __tmp_165.as_pointer(),
                                )
                            });
                            temporary!(
                                __tmp_166,
                                std_locale::constructor_1(__tmp_166.as_pointer())
                            );
                            std_locale::operator_eq(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(__tmp_166.as_pointer()),
                            )
                        },
                    )
                })
                .as_pointer(),
            ),
            '\n' as i8,
        )
    };
    0
}
pub fn advance_by_231(it: LvalueRef<Ptr<i8>>, mut n: i64, _a2: RandomAccessIteratorTag) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let _ptr = it.clone();
        _ptr.write(_ptr.read() + n)
    };
}
pub fn advance_by_232(it: LvalueRef<Ptr<i32>>, mut n: i64, _a2: RandomAccessIteratorTag) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let _ptr = it.clone();
        _ptr.write(_ptr.read() + n)
    };
}
pub fn advance_by_233(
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
pub fn advance_234(it: LvalueRef<Ptr<i8>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_231(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_235(it: LvalueRef<Ptr<i32>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_232(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_236(it: LvalueRef<RandomAccessIterator<i8>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_233(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn distance_between_237(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return (last - first) as i64 as isize;
}
pub fn distance_between_238(
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return (last - first) as i64 as isize;
}
pub fn distance_between_239(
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
pub fn distance_227(mut first: Ptr<i8>, mut last: Ptr<i8>) -> isize {
    return { distance_between_237(first, last, RandomAccessIteratorTag) };
}
pub fn distance_228(mut first: Ptr<i32>, mut last: Ptr<i32>) -> isize {
    return { distance_between_238(first, last, RandomAccessIteratorTag) };
}
pub fn distance_229(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_167: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_168: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_167,
                Constructor::construct(
                    __tmp_167.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_168,
                Constructor::construct(
                    __tmp_168.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_239(
                ParameterObject::bind(__tmp_167.as_pointer()),
                ParameterObject::bind(__tmp_168.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn next_222(it: Ptr<i8>, mut n: isize) -> Ptr<i8> {
    let it: Value<Ptr<i8>> = Rc::new(RefCell::new(it));
    {
        advance_234(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn next_224(it: Ptr<i32>, mut n: isize) -> Ptr<i32> {
    let it: Value<Ptr<i32>> = Rc::new(RefCell::new(it));
    {
        advance_235(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn next_226(
    __return: Ptr<RandomAccessIterator<i8>>,
    it: ParameterObject<RandomAccessIterator<i8>>,
    mut n: isize,
) {
    let it = it.as_pointer();
    {
        advance_236(LvalueRef::bind((it).clone()), n as i64)
    };
    Constructor::construct(__return.clone(), (((it).clone()).bind_rvalue(),));
    return;
}
pub fn basic_string_construct_122(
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
        operator_ne_0(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                let mut __tmp_169 = {
                    (  { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer().read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_169);
                    (*__b0).push(0)
                })
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_construct_189(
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
                let mut __tmp_170 = {
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .const_cast()
                        .read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_170);
                    (*__b0).push(0)
                })
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_construct_240(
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
                let mut __tmp_171 = {
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_171);
                    (*__b0).push(0)
                })
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_rbegin_123(
    self_: LvalueRef<Vec<i8>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_172: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_172 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay()).to_last()) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_rend_124(
    self_: LvalueRef<Vec<i8>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_173: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_173 = Rc::new(RefCell::new(RandomAccessIterator::Vec( self_ .decay() ) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_assign_197(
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
        let mut __tmp_174 = { n };
        let mut __tmp_175 = { c };
        self_.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).resize((*__b0).len() + (__tmp_174), __tmp_175);
            (*__b0).push(0);
            (self_).clone()
        })
    });
}
pub fn basic_string_assign_198(
    self_: LvalueRef<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) -> LvalueRef<Vec<i8>> {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        temporary!(__tmp_177: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_178: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_179: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_176: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            self_.write(
                (temporary!(__tmp_176, {
                    temporary!(
                        __tmp_177,
                        Constructor::construct(
                            __tmp_177.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_178,
                        Constructor::construct(
                            __tmp_178.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(__tmp_179 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                    basic_string_construct_240(
                        __tmp_176.as_pointer(),
                        ParameterObject::bind(__tmp_177.as_pointer()),
                        ParameterObject::bind(__tmp_178.as_pointer()),
                        LvalueRef::bind(__tmp_179.as_pointer()),
                    )
                }))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            );
            (self_).clone()
        }
    });
}
pub fn basic_string_insert_126(
    __return: Ptr<RandomAccessIterator<i8>>,
    self_: LvalueRef<Vec<i8>>,
    position: ParameterObject<RandomAccessIterator<i8>>,
    mut c: i8,
) {
    let position = position.as_pointer();
    let self_ = self_.as_pointer();
    let mut pos: usize = {
        temporary!(__tmp_181: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_181 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
        ),)
        {
            (__tmp_180,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((position).clone()).bind_lvalue_const(),
                    ((__tmp_180).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }) as usize
    };
    {
        let mut __tmp_182 = {
            vec![c; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>()
        };
        self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars(pos, (__tmp_182).chars()));
    };
    {
        temporary!(__tmp_183: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(pos as isize));
            Addition::addition(
                __return.clone(),
                (temporary!(
                    __tmp_183 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn basic_string_operator_EqualEqual_32(mut a: Ptr<i8>, b: LvalueRef<Const<Vec<i8>>>) -> bool {
    let b = b.const_cast();
    return 0 == (*b.upgrade().deref()).compare_chars(&(a).to_c_bytes()) as i32;
}
pub fn char_traits_eq_16(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_lt_17(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { a.read() } < { b.read() };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_length_188(mut chars: Ptr<i8>) -> usize {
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
pub fn char_traits_eof_100() -> i32 {
    return -1_i32 as i32;
}
pub fn char_traits_to_int_type_98(c: LvalueRef<Const<i8>>) -> i32 {
    let c = c.const_cast();
    {
        return ((c.read()) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_to_char_type_102(c: LvalueRef<Const<i32>>) -> i8 {
    let c = c.const_cast();
    return (c.read()) as i8;
}
pub fn char_traits_eq_int_type_101(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_locale::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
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
impl Constructor<()> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { fn construct ( __return: Ptr< Self > , __args: () ) { let () = __args; __return .write ( <Self >::default() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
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
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std___cpp2rust_regex_automaton_std_regex_traits_char___ {}
libcc2rs::foreign_struct!(std_is_array_std___cpp2rust_regex_automaton_std_regex_traits_char___);
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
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
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_3.with(|_| ());
    let _ = npos_11.with(|_| ());
    let _ = none_21.with(|_| ());
    let _ = ctype_22.with(|_| ());
    let _ = numeric_23.with(|_| ());
    let _ = collate_24.with(|_| ());
    let _ = time_25.with(|_| ());
    let _ = monetary_26.with(|_| ());
    let _ = messages_27.with(|_| ());
    let _ = all_28.with(|_| ());
    let _ = boolalpha_64.with(|_| ());
    let _ = dec_65.with(|_| ());
    let _ = fixed_66.with(|_| ());
    let _ = hex_67.with(|_| ());
    let _ = internal_68.with(|_| ());
    let _ = left_69.with(|_| ());
    let _ = oct_70.with(|_| ());
    let _ = right_71.with(|_| ());
    let _ = scientific_72.with(|_| ());
    let _ = showbase_73.with(|_| ());
    let _ = showpoint_74.with(|_| ());
    let _ = showpos_75.with(|_| ());
    let _ = skipws_76.with(|_| ());
    let _ = unitbuf_77.with(|_| ());
    let _ = uppercase_78.with(|_| ());
    let _ = adjustfield_79.with(|_| ());
    let _ = basefield_80.with(|_| ());
    let _ = floatfield_81.with(|_| ());
    let _ = badbit_82.with(|_| ());
    let _ = eofbit_83.with(|_| ());
    let _ = failbit_84.with(|_| ());
    let _ = goodbit_85.with(|_| ());
    let _ = app_86.with(|_| ());
    let _ = ate_87.with(|_| ());
    let _ = binary_88.with(|_| ());
    let _ = in_89.with(|_| ());
    let _ = out_90.with(|_| ());
    let _ = trunc_91.with(|_| ());
    let _ = __noreplace_92.with(|_| ());
    let _ = beg_93.with(|_| ());
    let _ = cur_94.with(|_| ());
    let _ = end_95.with(|_| ());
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
    let _ = id_39.with(|_| ());
    let _ = id_43.with(|_| ());
    let _ = id_41.with(|_| ());
    let _ = __cpp2rust_cout_buffer_128.with(|_| ());
    let _ = cout_130.with(|_| ());
    let _ = icase_134.with(|_| ());
    let _ = nosubs_135.with(|_| ());
    let _ = collate_136.with(|_| ());
    let _ = ECMAScript_137.with(|_| ());
    let _ = basic_138.with(|_| ());
    let _ = extended_139.with(|_| ());
    let _ = awk_140.with(|_| ());
    let _ = grep_141.with(|_| ());
    let _ = egrep_142.with(|_| ());
    let _ = __multiline_143.with(|_| ());
    let _ = __polynomial_144.with(|_| ());
    let _ = match_default_147.with(|_| ());
    let _ = match_not_bol_148.with(|_| ());
    let _ = match_not_eol_149.with(|_| ());
    let _ = match_not_bow_150.with(|_| ());
    let _ = match_not_eow_151.with(|_| ());
    let _ = match_not_null_152.with(|_| ());
    let _ = match_continuous_153.with(|_| ());
    let _ = match_prev_avail_154.with(|_| ());
    let _ = format_default_155.with(|_| ());
    let _ = error_collate_161.with(|_| ());
    let _ = error_ctype_162.with(|_| ());
    let _ = error_escape_163.with(|_| ());
    let _ = error_backref_164.with(|_| ());
    let _ = error_brack_165.with(|_| ());
    let _ = error_paren_166.with(|_| ());
    let _ = error_brace_167.with(|_| ());
    let _ = error_badbrace_168.with(|_| ());
    let _ = error_range_169.with(|_| ());
    let _ = error_space_170.with(|_| ());
    let _ = error_badrepeat_171.with(|_| ());
    let _ = error_complexity_172.with(|_| ());
    let _ = error_stack_173.with(|_| ());
    let _ = upper_175.with(|_| ());
    let _ = lower_176.with(|_| ());
    let _ = alpha_177.with(|_| ());
    let _ = digit_178.with(|_| ());
    let _ = xdigit_179.with(|_| ());
    let _ = space_180.with(|_| ());
    let _ = print_181.with(|_| ());
    let _ = graph_182.with(|_| ());
    let _ = cntrl_183.with(|_| ());
    let _ = punct_184.with(|_| ());
    let _ = alnum_185.with(|_| ());
    let _ = blank_186.with(|_| ());
    let _ = underscore_187.with(|_| ());
}
