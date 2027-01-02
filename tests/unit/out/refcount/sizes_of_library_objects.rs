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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_ {}
libcc2rs::shared_static!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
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
    pub tag: fn(LvalueRef<Const<std___any_value>>) -> Ptr<i8>,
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
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        clone: |__this| pure_virtual_call(),
        tag: |__this| pure_virtual_call(),
        type_: |__this| pure_virtual_call(),
    };
    pub fn clone_virtual(this: LvalueRef<Const<std___any_value>>) -> Ptr<std___any_value> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn tag_virtual(this: LvalueRef<Const<std___any_value>>) -> Ptr<i8> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().tag;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___any_value>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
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
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___any_value::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___any_value>>) {
        let _a0 = _a0.const_cast();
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
        field!(this, value_).write(if (field!(other, value_).cloned()).is_null() {
            Ptr::<std___any_value>::null()
        } else {
            { std___any_value::clone_virtual(LvalueRef::bind(field!(other, value_).cloned())) }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_any>) {
        let other = other.as_pointer();
        field!(this, value_).write(field!(other, value_).cloned());
        field!(other, value_).write(Ptr::<std___any_value>::null());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, value_).cloned();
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
        let mut value: Ptr<std___any_value> = field!(this, value_).cloned();
        field!(this, value_).write(field!(other, value_).cloned());
        field!(other, value_).write((value).clone());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, value_).cloned()).is_null());
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(if (field!(this, value_).cloned()).is_null() {
            ({ type_info_of_1(Ptr::<i8>::from_string_literal(b"v")) }).const_cast()
        } else {
            ({ std___any_value::type__virtual(LvalueRef::bind(field!(this, value_).cloned())) })
                .const_cast()
        });
    }
}
impl Destructible for std_any {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_any::reset(LvalueRef::bind(this.clone()))
        };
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
        {
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(copy.as_pointer()),
            )
        };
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
        {
            std_any::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(moved.as_pointer()),
            )
        };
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct anon_2 {
    #[offset(0)]
    pub __low: u32,
    #[offset(4)]
    pub __high: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct __atomic_wide_counter {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl __atomic_wide_counter {
    pub fn __value64(this: Ptr<Self>) -> Ptr<u64> {
        this.reinterpret_cast()
    }
    pub fn __value32(this: Ptr<Self>) -> Ptr<anon_2> {
        this.reinterpret_cast()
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
#[byte_size(48)]
pub struct __pthread_cond_s {
    #[offset(0)]
    #[byte_size(8)]
    pub __wseq: __atomic_wide_counter,
    #[offset(8)]
    #[byte_size(8)]
    pub __g1_start: __atomic_wide_counter,
    #[offset(16)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_refs: Box<[u32]>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_size: Box<[u32]>,
    #[offset(32)]
    pub __g1_orig_size: u32,
    #[offset(36)]
    pub __wrefs: u32,
    #[offset(40)]
    #[byte_size(8)]
    #[array_len(2)]
    pub __g_signals: Box<[u32]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___false__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_int__int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_int__int___true__
{
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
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
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_int_ {}
impl std_equal_to_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } == { b.read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } < { b.read() };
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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct std___cpp2rust_tuple_elements_0__char__int__char_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_tuple_elements_1__int__char_,
    #[offset(8)]
    pub element: i8,
}
impl std___cpp2rust_tuple_elements_0__char__int__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_0__char__int__char_ {
    fn default() -> Self {
        {
            std___cpp2rust_tuple_elements_0__char__int__char_ {
                __base: <std___cpp2rust_tuple_elements_1__int__char_>::default(),
                element: 0_i8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_1__int__char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2__char_,
    #[offset(4)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1__int__char_ {
    fn default() -> Self {
        {
            std___cpp2rust_tuple_elements_1__int__char_ {
                __base: <std___cpp2rust_tuple_elements_2__char_>::default(),
                element: 0_i32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2__char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_3_,
    #[offset(0)]
    pub element: i8,
}
impl std___cpp2rust_tuple_elements_2__char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2__char_ {
    fn default() -> Self {
        {
            std___cpp2rust_tuple_elements_2__char_ {
                __base: <std___cpp2rust_tuple_elements_3_>::default(),
                element: 0_i8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_3_ {}
impl std___cpp2rust_tuple_elements_3_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_3_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_3_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char___int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(8)]
    #[byte_size(32)]
    pub element: Vec<i8>,
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char___int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1__int_>::default());
        field!(this, element).write(vec![0]);
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char___int_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        field!(this, element)
            .write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1__int_ {
    fn default() -> Self {
        {
            std___cpp2rust_tuple_elements_1__int_ {
                __base: <std___cpp2rust_tuple_elements_2_>::default(),
                element: 0_i32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_5(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char___int_>,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_6(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_7(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char___int_>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_char__int__char_ {
    pub fn construct(this: Ptr<Self>) {
        field!(this, __elements)
            .write(<std___cpp2rust_tuple_elements_0__char__int__char_>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_char__int__char__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct std_tuple_char__int__char_ {
    #[offset(0)]
    #[byte_size(12)]
    pub __elements: std___cpp2rust_tuple_elements_0__char__int__char_,
}
impl std_tuple_std_basic_string_char___int_ {
    pub fn construct(this: Ptr<Self>) {
        std___cpp2rust_tuple_elements_0__std_basic_string_char___int_::constructor_1(field_ptr!(
            this, __elements
        ));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std_basic_string_char___int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible)]
#[byte_size(40)]
pub struct std_tuple_std_basic_string_char___int_ {
    #[offset(0)]
    #[byte_size(40)]
    pub __elements: std___cpp2rust_tuple_elements_0__std_basic_string_char___int_,
}
impl std_tuple_std_basic_string_char___int_ {
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_std_basic_string_char___int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char___int_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
    fn __assign_28_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_basic_string_char___int_>>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            match (
                ({ __cpp2rust_element_7(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .const_cast(),
                ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer(),
            ) {
                (__tmp_0, __tmp_1) => {
                    __tmp_1.write({ (*__tmp_0.upgrade().deref()).clone() });
                }
            };
            let __rhs = ({
                __cpp2rust_element_6(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .const_cast()
            .read();
            ({
                __cpp2rust_element_4(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
    fn __assign_moved_30_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_tuple_std_basic_string_char___int_>,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            match (
                ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer(),
                ({ __cpp2rust_element_5(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer(),
            ) {
                (__tmp_2, __tmp_3) => {
                    __tmp_3.write(__tmp_2.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                }
            };
            let __rhs = ({
                __cpp2rust_element_4(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .as_pointer()
            .read();
            ({
                __cpp2rust_element_4(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
}
impl CopyAssignable for std_tuple_std_basic_string_char___int_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_tuple_std_basic_string_char___int_>>,
    ) -> LvalueRef<std_tuple_std_basic_string_char___int_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            std_tuple_std_basic_string_char___int_::__assign_28_class_std_basic_string_char__int_0_1(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
                <std___cpp2rust_indices_0__1_>::default(),
            )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_tuple_std_basic_string_char___int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_tuple_std_basic_string_char___int_>,
    ) -> LvalueRef<std_tuple_std_basic_string_char___int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_tuple_std_basic_string_char___int_::__assign_moved_30_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_int__int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_15(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_18(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_14(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_19(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_15(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_20(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_23(allocator: LvalueRef<Const<CxxAllocator<i32>>>, mut object: Ptr<i32>) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_25(
    __return: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_26(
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
pub fn __cpp2rust_copied_27(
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
pub fn __cpp2rust_same_allocator_28(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_29(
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
pub fn __cpp2rust_same_allocator_30(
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
pub fn __cpp2rust_takes_memory_31(
    a: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_32(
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
pub fn __cpp2rust_takes_memory_33(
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
pub fn __cpp2rust_move_allocator_34(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_35(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_36(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_37(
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
pub fn __cpp2rust_replaces_allocator_38(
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
pub fn __cpp2rust_copy_allocator_39(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_40(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_41(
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
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
}
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
            }
        }
    }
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
libcc2rs::shared_static!(
    pub static npos_44: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_45 = usize;
pub const anon_45___local: anon_45 = 3;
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
            temporary!(__tmp_4: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_4,   { __cpp2rust_copied_27 ( __tmp_4.as_pointer() , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ) ))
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
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_45___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_45___local as usize
        };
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
                __cpp2rust_takes_memory_33(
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
                    __cpp2rust_move_allocator_36(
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
            __cpp2rust_same_allocator_30(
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
        })) && (n > (anon_45___local as usize))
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
                __cpp2rust_replaces_allocator_37(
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
                __cpp2rust_copy_allocator_41(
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
pub type std_errc = i32;
pub const std_errc_address_family_not_supported: std_errc = 97;
pub const std_errc_address_in_use: std_errc = 98;
pub const std_errc_address_not_available: std_errc = 99;
pub const std_errc_already_connected: std_errc = 106;
pub const std_errc_argument_list_too_long: std_errc = 7;
pub const std_errc_argument_out_of_domain: std_errc = 33;
pub const std_errc_bad_address: std_errc = 14;
pub const std_errc_bad_file_descriptor: std_errc = 9;
pub const std_errc_bad_message: std_errc = 74;
pub const std_errc_broken_pipe: std_errc = 32;
pub const std_errc_connection_aborted: std_errc = 103;
pub const std_errc_connection_already_in_progress: std_errc = 114;
pub const std_errc_connection_refused: std_errc = 111;
pub const std_errc_connection_reset: std_errc = 104;
pub const std_errc_cross_device_link: std_errc = 18;
pub const std_errc_destination_address_required: std_errc = 89;
pub const std_errc_device_or_resource_busy: std_errc = 16;
pub const std_errc_directory_not_empty: std_errc = 39;
pub const std_errc_executable_format_error: std_errc = 8;
pub const std_errc_file_exists: std_errc = 17;
pub const std_errc_file_too_large: std_errc = 27;
pub const std_errc_filename_too_long: std_errc = 36;
pub const std_errc_function_not_supported: std_errc = 38;
pub const std_errc_host_unreachable: std_errc = 113;
pub const std_errc_identifier_removed: std_errc = 43;
pub const std_errc_illegal_byte_sequence: std_errc = 84;
pub const std_errc_inappropriate_io_control_operation: std_errc = 25;
pub const std_errc_interrupted: std_errc = 4;
pub const std_errc_invalid_argument: std_errc = 22;
pub const std_errc_invalid_seek: std_errc = 29;
pub const std_errc_io_error: std_errc = 5;
pub const std_errc_is_a_directory: std_errc = 21;
pub const std_errc_message_size: std_errc = 90;
pub const std_errc_network_down: std_errc = 100;
pub const std_errc_network_reset: std_errc = 102;
pub const std_errc_network_unreachable: std_errc = 101;
pub const std_errc_no_buffer_space: std_errc = 105;
pub const std_errc_no_child_process: std_errc = 10;
pub const std_errc_no_link: std_errc = 67;
pub const std_errc_no_lock_available: std_errc = 37;
pub const std_errc_no_message_available: std_errc = 61;
pub const std_errc_no_message: std_errc = 42;
pub const std_errc_no_protocol_option: std_errc = 92;
pub const std_errc_no_space_on_device: std_errc = 28;
pub const std_errc_no_stream_resources: std_errc = 63;
pub const std_errc_no_such_device_or_address: std_errc = 6;
pub const std_errc_no_such_device: std_errc = 19;
pub const std_errc_no_such_file_or_directory: std_errc = 2;
pub const std_errc_no_such_process: std_errc = 3;
pub const std_errc_not_a_directory: std_errc = 20;
pub const std_errc_not_a_socket: std_errc = 88;
pub const std_errc_not_a_stream: std_errc = 60;
pub const std_errc_not_connected: std_errc = 107;
pub const std_errc_not_enough_memory: std_errc = 12;
pub const std_errc_not_supported: std_errc = 95;
pub const std_errc_operation_canceled: std_errc = 125;
pub const std_errc_operation_in_progress: std_errc = 115;
pub const std_errc_operation_not_permitted: std_errc = 1;
pub const std_errc_operation_not_supported: std_errc = 95;
pub const std_errc_operation_would_block: std_errc = 11;
pub const std_errc_owner_dead: std_errc = 130;
pub const std_errc_permission_denied: std_errc = 13;
pub const std_errc_protocol_error: std_errc = 71;
pub const std_errc_protocol_not_supported: std_errc = 93;
pub const std_errc_read_only_file_system: std_errc = 30;
pub const std_errc_resource_deadlock_would_occur: std_errc = 35;
pub const std_errc_resource_unavailable_try_again: std_errc = 11;
pub const std_errc_result_out_of_range: std_errc = 34;
pub const std_errc_state_not_recoverable: std_errc = 131;
pub const std_errc_stream_timeout: std_errc = 62;
pub const std_errc_text_file_busy: std_errc = 26;
pub const std_errc_timed_out: std_errc = 110;
pub const std_errc_too_many_files_open_in_system: std_errc = 23;
pub const std_errc_too_many_files_open: std_errc = 24;
pub const std_errc_too_many_links: std_errc = 31;
pub const std_errc_too_many_symbolic_link_levels: std_errc = 40;
pub const std_errc_value_too_large: std_errc = 75;
pub const std_errc_wrong_protocol_type: std_errc = 91;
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write((*what.upgrade().deref()).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, mut what: Ptr<i8>) {
        std_exception::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write({
            let mut __bytes = (what).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_logic_error>>) {
        let _a0 = _a0.const_cast();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_logic_error>) {
        let _a0 = _a0.as_pointer();
        std_exception::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_logic_error::__VTABLE_0));
        field!(this, __what)
            .write(field!(_a0, __what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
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
                LvalueRef::bind(({ generic_category_46() }).const_cast()),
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
                category_: (({ generic_category_46() }).const_cast()),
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
        {
            std_error_code::assign(
                LvalueRef::bind(this.clone()),
                0,
                LvalueRef::bind(({ system_category_47() }).const_cast()),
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
                category_: (({ system_category_47() }).const_cast()),
            }
        }
    }
}
pub fn operator_eq_48(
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
            temporary!(__tmp_5: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_48(
                    LvalueRef::bind(__tmp_5.as_pointer()),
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
                    LvalueRef::bind(({ generic_category_46() }).const_cast()),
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
pub fn generic_category_46() -> LvalueRef<Const<std_error_category>> {
    let _ = category_49.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_49.with(|v| v.as_pointer()), __base));
}
pub fn system_category_47() -> LvalueRef<Const<std_error_category>> {
    let _ = category_50.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_50.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_6, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_6.as_pointer(),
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
            temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_7 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_8, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_8.as_pointer(),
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
            temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_9 = Rc::new(RefCell::new({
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
            temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_10 = Rc::new(RefCell::new({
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
libcc2rs::shared_static!(
    static category_49: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_49.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
libcc2rs::shared_static!(
    static category_50: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_50.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_complex_float_ {
    #[offset(0)]
    re_: f32,
    #[offset(4)]
    im_: f32,
}
impl std_complex_float_ {
    pub fn constructor_1(this: Ptr<Self>, re: LvalueRef<Const<f32>>, im: LvalueRef<Const<f32>>) {
        let re = re.const_cast();
        let im = im.const_cast();
        field!(this, re_).write(re.read());
        field!(this, im_).write(im.read());
    }
    pub fn real_4(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        return field!(this, re_).read();
    }
    pub fn imag_5(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        return field!(this, im_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_int_ {}
impl std___cpp2rust_key_of_set_int_ {
    pub fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__int_ {}
impl std___cpp2rust_key_of_map_int__int_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_20 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_int_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<i32>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __node_).write(Ptr::<std___cpp2rust_tree_node_int_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<i32>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_tree_node_int_> = field!(this, __node_).cloned();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<i32>> = field!(this, __allocator_).cloned();
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind((other ).clone() )));
        if this != (other) {
            {
                std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, __node_).cloned()).is_null()) {
            {
                __cpp2rust_delete_21(
                    LvalueRef::bind(field!(this, __allocator_).cloned()),
                    field!(this, __node_).cloned(),
                )
            };
        }
        {
            let __p = field!(this, __allocator_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: Ptr::<std___cpp2rust_tree_node_int_>::null(),
                __allocator_: Ptr::<CxxAllocator<i32>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<i32>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_22 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_tree_iterator_int__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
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
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_ne_51(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
pub fn operator_ne_52(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_26(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this.clone()) ,   { std_deque_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
        };
    }
    pub fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_int__std_allocator_int__>) {
        let other = other.as_pointer();
        field!(this, slots_).write(field!(other, slots_).cloned());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, first_).write(field!(other, first_).read());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        field!(other, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(other, capacity_).write(0_usize);
        field!(other, first_).write(0_usize);
        field!(other, size_).write(0_usize);
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), 0_usize)
        };
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            elem!(
                field!(this, slots_).cloned(),
                ((field!(this, first_).read()).wrapping_add(i))
                    & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
            )
            .read(),
        );
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_int__std_allocator_int__::__new_63_int(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        {
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    field!(this, first_).read()
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            {
                std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this.clone()))
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_23(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        };
    }
    fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, slots_)).bind_lvalue(),
            (field_ptr!(other, slots_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_29(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            {
                std_deque_int__std_allocator_int__::__swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                let position: Value<std___cpp2rust_deque_iterator_int__false_> =
                    Rc::new(RefCell::new({
                        std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                            (other).clone(),
                        ))
                    }));
                'loop_: while {
                    temporary!(__tmp_11: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_11 = Rc::new(RefCell::new({
                                std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                    (other).clone(),
                                ))
                            }))
                        );
                        operator_ne_52(
                            LvalueRef::bind(position.as_pointer()),
                            LvalueRef::bind(__tmp_11.as_pointer()),
                        )
                    }
                } {
                    'for_body: {
                        {
                            std_deque_int__std_allocator_int__::push_back_46(
                                LvalueRef::bind(this.clone()),
                                RvalueRef::bind(
                                    ({
                                        std___cpp2rust_deque_iterator_int__false_::operator_deref(
                                            LvalueRef::bind(position.as_pointer()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            )
                        };
                    }
                    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                        position.as_pointer(),
                    ));
                }
            }
            ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind((other).clone())) });
        }
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, size_).read() < field!(this, capacity_).read() {
            return;
        }
        let mut capacity: usize = if field!(this, capacity_).read() == 0_usize {
            8_usize
        } else {
            (field!(this, capacity_).read()).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<i32>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[Ptr<i32>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    elem!(slots, i).write(
                        elem!(
                            field!(this, slots_).cloned(),
                            ((field!(this, first_).read()).wrapping_add(i))
                                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                        )
                        .read(),
                    );
                }
                i.prefix_inc();
            }
        }
        field!(this, slots_).cloned().delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this.clone()))
        };
        elem!(
            field!(this, slots_).cloned(),
            ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn assign_15_class_std___cpp2rust_deque_iterator_int__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_int__true_,
        last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(last));
        let mut assigned: usize = 0_usize;
        'loop_: while (assigned < field!(this, size_).read())
            && ({
                operator_ne_51(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            })
        {
            let __rhs = ({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read();
            ({
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    assigned,
                )
            })
            .as_pointer()
            .write(__rhs);
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        'loop_: while field!(this, size_).read() > assigned {
            {
                std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this.clone()))
            };
        }
        ({
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this.clone()) , { ( *first.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , )
        });
    }
    fn __new_63_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_element_18(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_element_19(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_int__true_,
        last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while {
            operator_ne_51(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                std_deque_int__std_allocator_int__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_deque_iterator_int__true_::operator_deref(
                                LvalueRef::bind(first.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            };
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, slots_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_38(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
                };
            }
            ({
                __cpp2rust_copy_allocator_40(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            {
                std_deque_int__std_allocator_int__::assign_15_class_std___cpp2rust_deque_iterator_int__true__0 ( LvalueRef::bind(this.clone()) ,   { std_deque_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
            };
            if {
                __cpp2rust_takes_memory_32(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_35(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                {
                    std_deque_int__std_allocator_int__::__swap(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_deque_int__std_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_void____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_void_>,
}
impl std_function_void____ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_void____>>) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_void_>::null());
        if !((field!(other, callable_).cloned()).is_null()) {
            let __rhs = {
                std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
                    field!(other, callable_).cloned(),
                ))
            };
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_void____>) {
        let other = other.as_pointer();
        field!(this, callable_).write(field!(other, callable_).cloned());
        field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_void_>::null());
    }
}
impl Destructible for std_function_void____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, callable_).cloned();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_void____ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_void____>>,
    ) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            let mut callable: Ptr<std___cpp2rust_callable_base_void_> =
                if (field!(other, callable_).cloned()).is_null() {
                    Ptr::<std___cpp2rust_callable_base_void_>::null()
                } else {
                    {
                        std___cpp2rust_callable_base_void_::clone_virtual(LvalueRef::bind(
                            field!(other, callable_).cloned(),
                        ))
                    }
                };
            {
                let __p = field!(this, callable_).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write((callable).clone());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_function_void____ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_void____>,
    ) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                let __p = field!(this, callable_).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write(field!(other, callable_).cloned());
            field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_void_>::null());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_function_void____ {
    fn default() -> Self {
        {
            std_function_void____ {
                callable_: Ptr::<std___cpp2rust_callable_base_void_>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_void__int_ptr__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_void__int_ptr_>,
}
impl std_function_void__int_ptr__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_void__int_ptr__>>) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_void__int_ptr_>::null());
        if !((field!(other, callable_).cloned()).is_null()) {
            let __rhs = {
                std___cpp2rust_callable_base_void__int_ptr_::clone_virtual(LvalueRef::bind(
                    field!(other, callable_).cloned(),
                ))
            };
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_void__int_ptr__>) {
        let other = other.as_pointer();
        field!(this, callable_).write(field!(other, callable_).cloned());
        field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_void__int_ptr_>::null());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: Ptr<i32>) {
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            std::process::abort();
        }
        ({
            std___cpp2rust_callable_base_void__int_ptr_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                (args).clone(),
            )
        });
        return;
    }
}
impl Destructible for std_function_void__int_ptr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, callable_).cloned();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl CopyAssignable for std_function_void__int_ptr__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_function_void__int_ptr__>>,
    ) -> LvalueRef<std_function_void__int_ptr__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            let mut callable: Ptr<std___cpp2rust_callable_base_void__int_ptr_> =
                if (field!(other, callable_).cloned()).is_null() {
                    Ptr::<std___cpp2rust_callable_base_void__int_ptr_>::null()
                } else {
                    {
                        std___cpp2rust_callable_base_void__int_ptr_::clone_virtual(LvalueRef::bind(
                            field!(other, callable_).cloned(),
                        ))
                    }
                };
            {
                let __p = field!(this, callable_).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write((callable).clone());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_function_void__int_ptr__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_function_void__int_ptr__>,
    ) -> LvalueRef<std_function_void__int_ptr__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                let __p = field!(this, callable_).cloned();
                if !__p.is_null() {
                    let __p = __p.clone();
                    let __f = __p.with(|__s| __s.__vptr).get().__delete;
                    __f(__p);
                }
            };
            field!(this, callable_).write(field!(other, callable_).cloned());
            field!(other, callable_)
                .write(Ptr::<std___cpp2rust_callable_base_void__int_ptr_>::null());
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_function_void__int_ptr__ {
    fn default() -> Self {
        {
            std_function_void__int_ptr__ {
                callable_: Ptr::<std___cpp2rust_callable_base_void__int_ptr_>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_void_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__VTable>,
}
pub struct std___cpp2rust_callable_base_void__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_void_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_void_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_void_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_void_>),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_>,
    pub type_:
        fn(LvalueRef<Const<std___cpp2rust_callable_base_void_>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__VTable =
        std___cpp2rust_callable_base_void__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void_>(
                c"St24__cpp2rust_callable_baseIvJEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_void_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_void_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_void_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void_::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_void__int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_void__int_ptr__VTable>,
}
pub struct std___cpp2rust_callable_base_void__int_ptr__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_void__int_ptr_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_void__int_ptr_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_void__int_ptr_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_void__int_ptr_>, Ptr<i32>),
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__int_ptr_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__int_ptr_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_void__int_ptr_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_void__int_ptr_ {
    const __VTABLE_0: std___cpp2rust_callable_base_void__int_ptr__VTable =
        std___cpp2rust_callable_base_void__int_ptr__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_void__int_ptr_>(
                c"St24__cpp2rust_callable_baseIvJPiEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_void__int_ptr_>,
        __a0: Ptr<i32>,
    ) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__int_ptr_>>,
    ) -> Ptr<std___cpp2rust_callable_base_void__int_ptr_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_void__int_ptr_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_void__int_ptr_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_void__int_ptr_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__int_ptr_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__int_ptr_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_void__int_ptr_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_ptr_::__VTABLE_0,
        ));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__int_ptr_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_ptr_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_void__int_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_void__int_ptr_::__VTABLE_0,
        ));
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
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
pub fn __cpp2rust_next_bucket_count_53(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_54.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_55.with(|rc| rc.borrow()[__idx0])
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
            primes_55.with(|rc| rc.borrow()[__idx0])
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_ne_56(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_,
    #[offset(8)]
    pub __bucket_: usize,
    #[offset(16)]
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_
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
    hash_: std_hash_int_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_int_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_25 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_12: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_12 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_56 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , ) }   } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_53 ( n , ) }   ;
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
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); let mut code : usize =   { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,  (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast().read()  , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_91_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} fn __new_77_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __find_91_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_39 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
libcc2rs::shared_static!(
    static small_54: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
libcc2rs::shared_static!(
    static primes_55: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_13: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_14: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std___cpp2rust_thread_main_ {}
impl std_default_delete_std___cpp2rust_thread_main_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<std___cpp2rust_thread_main>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(8usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std___cpp2rust_thread_main>,
}
impl std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_thread_main > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_thread_main > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_thread_main_ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_thread_main_ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_thread_main_ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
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
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
impl std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        other: LvalueRef<std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_>,
        _a2: TrueType,
    ) {
        let other = other.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
        std_function_void__int_ptr__::constructor_4(
            field_ptr!(this, deleter_),
            RvalueRef::bind(
                ({
                    std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__get_5(
                        LvalueRef::bind((other).clone()),
                    )
                })
                .as_pointer(),
            ),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub deleter_: std_function_void__int_ptr__,
}
impl std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __get_5(this: LvalueRef<Self>) -> LvalueRef<std_function_void__int_ptr__> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, deleter_));
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        std_function_void__int_ptr__::operator_call(
            LvalueRef::bind(field_ptr!(this, deleter_)),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
        std_function_void__int_ptr__::constructor_3(
            field_ptr!(this, deleter_),
            LvalueRef::bind(field_ptr!(_a0, deleter_)),
        );
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
        std_function_void__int_ptr__::constructor_4(
            field_ptr!(this, deleter_),
            RvalueRef::bind(field_ptr!(_a0, deleter_)),
        );
    }
    pub fn __assign_9_int_ptr_class_std_function_void__int_ptr___0(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        other: LvalueRef<std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
        assign!(
            *field_ptr!(this, deleter_) = RvalueRef(
                *({
                    std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__get_5(
                        LvalueRef::bind((other).clone()),
                    )
                })
                .as_pointer()
            )
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_ {
                pointer_: Ptr::<i32>::null(),
                deleter_: <std_function_void__int_ptr__>::default(),
            }
        }
    }
}
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_thread_main>) {
        std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_ , }
impl std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_thread_main> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_std___cpp2rust_thread_main_ptr__std_default_delete_std___cpp2rust_thread_main___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<std___cpp2rust_thread_main>::null());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn construct(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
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
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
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
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_int__std_function_void__int_ptr___ {
    pub fn construct(this: Ptr<Self>) {
        field!(this, data_).write(
            <std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_>::default(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_ptr_int__std_function_void__int_ptr___ {
    #[offset(0)]
    #[byte_size(16)]
    data_: std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_,
}
impl std_unique_ptr_int__std_function_void__int_ptr___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_function_void__int_ptr___>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_int__std_function_void__int_ptr___::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_function_void__int_ptr___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, data_)));
    }
}
impl MoveAssignable for std_unique_ptr_int__std_function_void__int_ptr___ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_function_void__int_ptr___>,
    ) -> LvalueRef<std_unique_ptr_int__std_function_void__int_ptr___> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_function_void__int_ptr____false_::__assign_9_int_ptr_class_std_function_void__int_ptr___0 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_int__std_function_void__int_ptr___::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(this: Ptr<Self>, other: LvalueRef<Const<std_shared_ptr_int_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn constructor_11(this: Ptr<Self>, other: RvalueRef<std_shared_ptr_int_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<i32>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_shared_ptr_int_>) {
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
}
impl Destructible for std_shared_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_int_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_int_>>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_16: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_16,
                        std_shared_ptr_int_::constructor_9(
                            __tmp_16.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_int_>,
    ) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_17: Value<std_shared_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_17,
                        std_shared_ptr_int_::constructor_11(
                            __tmp_17.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_int_ {
    fn default() -> Self {
        {
            std_shared_ptr_int_ {
                pointer_: Ptr::<i32>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_int_>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std___cpp2rust_future_state_int__::__new_block_39_class_std___cpp2rust_future_state_int_ ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_this_43_class_std___cpp2rust_future_state_int_ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std___cpp2rust_future_state_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_int_>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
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
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<std___cpp2rust_future_state_int_>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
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
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_future_state_int_> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
    fn __new_block_39_class_std___cpp2rust_future_state_int_(
        mut p: Ptr<std___cpp2rust_future_state_int_>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(120usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std___cpp2rust_future_state_int__  as ZeroInitialization>::zero_init()); std___pointer_block_std___cpp2rust_future_state_int__::constructor_1(__p.clone(), (p ).clone() ) ;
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
                        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_42_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std___cpp2rust_future_state_int_>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_class_std___cpp2rust_future_state_int_(
        this: LvalueRef<Self>,
        mut p: Ptr<std___cpp2rust_future_state_int_>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std___cpp2rust_future_state_int__::__share_42_class_std___cpp2rust_future_state_int__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_18: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_18,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_9(
                            __tmp_18.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_future_state_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_19: Value<std_shared_ptr_std___cpp2rust_future_state_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_19,
                        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_11(
                            __tmp_19.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_shared_ptr_std___cpp2rust_future_state_int__ {
    fn default() -> Self {
        {
            std_shared_ptr_std___cpp2rust_future_state_int__ {
                pointer_: Ptr::<std___cpp2rust_future_state_int_>::null(),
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
pub struct std_weak_ptr_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_weak_ptr_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<std_weak_ptr_int_>>) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire_weak(field!(this, block_).cloned())
        };
    }
    pub fn constructor_5(this: Ptr<Self>, other: RvalueRef<std_weak_ptr_int_>) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<i32>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_weak_ptr_int_>) {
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
}
impl Destructible for std_weak_ptr_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release_weak(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_weak_ptr_int_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_weak_ptr_int_>>,
    ) -> LvalueRef<std_weak_ptr_int_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_20: Value<std_weak_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_weak_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_20,
                        std_weak_ptr_int_::constructor_2(
                            __tmp_20.as_pointer(),
                            LvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_weak_ptr_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_weak_ptr_int_>,
    ) -> LvalueRef<std_weak_ptr_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_21: Value<std_weak_ptr_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_weak_ptr_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_21,
                        std_weak_ptr_int_::constructor_5(
                            __tmp_21.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_weak_ptr_int_ {
    fn default() -> Self {
        {
            std_weak_ptr_int_ {
                pointer_: Ptr::<i32>::null(),
                block_: Ptr::<std___control_block>::null(),
            }
        }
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
pub struct std___pointer_block_std___cpp2rust_future_state_int__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_future_state_int_>,
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std___cpp2rust_future_state_int__>(
            c"St15__pointer_blockISt23__cpp2rust_future_stateIiEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int__,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std___cpp2rust_future_state_int__>()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                    offset_of_field!(
                        std___pointer_block_std___cpp2rust_future_state_int__,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std___cpp2rust_future_state_int__::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std___cpp2rust_future_state_int__>(
                        offset_of_field!(
                            std___pointer_block_std___cpp2rust_future_state_int__,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std___cpp2rust_future_state_int__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_future_state_int__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std___cpp2rust_future_state_int_>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, pointer_).cloned();
            if !__p.is_null() {
                let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std___cpp2rust_future_state_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_future_state_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std___cpp2rust_future_state_int__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_std___cpp2rust_future_state_int__ {}
pub fn make_shared_57(__return: Ptr<std_shared_ptr_std___cpp2rust_future_state_int__>) {
    let mut p: Ptr<std___cpp2rust_future_state_int_> = {
        let __p = Ptr::alloc(<std___cpp2rust_future_state_int_ as ZeroInitialization>::zero_init());
        std___cpp2rust_future_state_int_::constructor_1(__p.clone());
        __p
    };
    std_shared_ptr_std___cpp2rust_future_state_int__::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn operator_ne_58(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_future_state_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return {
        std_shared_ptr_std___cpp2rust_future_state_int__::to_bool(LvalueRef::bind((p).clone()))
    };
}
pub fn __cpp2rust_check_thread_59(mut error: i32) {
    if error != 0 {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_system_error as ZeroInitialization>::zero_init());
                std_system_error::constructor_4(
                    __p.clone(),
                    error,
                    LvalueRef::bind(({ generic_category_46() }).const_cast()),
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_defer_lock_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_try_to_lock_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_adopt_lock_t {}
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
        {
            __cpp2rust_check_thread_59(libcc2rs::c_pthread_mutex_lock(field_ptr!(this, mutex_)))
        };
    }
    pub fn try_lock(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return libcc2rs::c_pthread_mutex_trylock(field_ptr!(this, mutex_)) == 0;
    }
    pub fn unlock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_unlock(field_ptr!(this, mutex_));
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadMutex> {
        let this = this.as_pointer();
        return field_ptr!(this, mutex_);
    }
}
impl Destructible for std_mutex {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_mutex_destroy(field_ptr!(this, mutex_));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(8)]
pub struct std_lock_guard_std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_mutex>,
}
impl std_lock_guard_std_mutex_ {
    pub fn constructor_1(this: Ptr<Self>, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        {
            std_mutex::lock(LvalueRef::bind((field!(this, mutex_).cloned()).clone()))
        };
    }
}
impl Destructible for std_lock_guard_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_mutex::unlock(LvalueRef::bind((field!(this, mutex_).cloned()).clone()))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_unique_lock_std_mutex_ {
    #[offset(0)]
    #[byte_size(8)]
    mutex_: Ptr<std_mutex>,
    #[offset(8)]
    owns_: bool,
}
impl std_unique_lock_std_mutex_ {
    pub fn constructor_2(this: Ptr<Self>, mutex: LvalueRef<std_mutex>) {
        let mutex = mutex.as_pointer();
        field!(this, mutex_).write((mutex).clone());
        field!(this, owns_).write(false);
        {
            std_unique_lock_std_mutex_::lock(LvalueRef::bind(this.clone()))
        };
    }
    pub fn lock(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_unique_lock_std_mutex_::check(LvalueRef::bind(this.clone()))
        };
        {
            std_mutex::lock(LvalueRef::bind(field!(this, mutex_).cloned()))
        };
        field!(this, owns_).write(true);
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<std_mutex> {
        let this = this.as_pointer();
        let mut mutex: Ptr<std_mutex> = field!(this, mutex_).cloned();
        field!(this, mutex_).write(Ptr::<std_mutex>::null());
        field!(this, owns_).write(false);
        return mutex;
    }
    pub fn mutex(this: LvalueRef<Const<Self>>) -> Ptr<std_mutex> {
        let this = this.const_cast();
        return field!(this, mutex_).cloned();
    }
    fn check(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if (field!(this, mutex_).cloned()).is_null() {
            {
                __cpp2rust_check_thread_59(libc::EPERM)
            };
        }
        if field!(this, owns_).read() {
            {
                __cpp2rust_check_thread_59(libc::EDEADLK)
            };
        }
    }
}
impl Destructible for std_unique_lock_std_mutex_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, owns_).read() {
            {
                std_mutex::unlock(LvalueRef::bind(field!(this, mutex_).cloned()))
            };
        }
    }
}
pub type std_cv_status = i32;
pub const std_cv_status_no_timeout: std_cv_status = 0;
pub const std_cv_status_timeout: std_cv_status = 1;
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct std_condition_variable {
    #[offset(0)]
    #[byte_size(48)]
    cond_: PthreadCond,
}
impl std_condition_variable {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, cond_).write(Default::default());
    }
    pub fn notify_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_cond_signal(field_ptr!(this, cond_));
    }
    pub fn notify_all(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        libcc2rs::c_pthread_cond_broadcast(field_ptr!(this, cond_));
    }
    pub fn wait(this: LvalueRef<Self>, lock: LvalueRef<std_unique_lock_std_mutex_>) {
        let this = this.as_pointer();
        let lock = lock.as_pointer();
        libcc2rs::c_pthread_cond_wait(field_ptr!(this, cond_), {
            std_mutex::native_handle(LvalueRef::bind({
                std_unique_lock_std_mutex_::mutex(LvalueRef::bind((lock).clone()))
            }))
        });
    }
    pub fn native_handle(this: LvalueRef<Self>) -> Ptr<PthreadCond> {
        let this = this.as_pointer();
        return field_ptr!(this, cond_);
    }
}
impl Destructible for std_condition_variable {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        0;
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_thread_main {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_thread_main_VTable>,
}
pub struct std___cpp2rust_thread_main_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___cpp2rust_thread_main>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_thread_main>),
    pub __destroy: fn(Ptr<std___cpp2rust_thread_main>),
    pub run: fn(LvalueRef<std___cpp2rust_thread_main>),
}
impl std___cpp2rust_thread_main {
    const __VTABLE_0: std___cpp2rust_thread_main_VTable = std___cpp2rust_thread_main_VTable {
        __type: TypeInfo::of::<std___cpp2rust_thread_main>(c"St22__cpp2rust_thread_main"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        run: |__this| pure_virtual_call(),
    };
    pub fn run_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().run;
        __f(this)
    }
}
impl std___cpp2rust_thread_main {
    fn delete_virtual(__p: Ptr<std___cpp2rust_thread_main>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_thread_main>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_thread_main {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_thread_main>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_thread_main::__VTABLE_0));
    }
}
pub fn __cpp2rust_run_thread_60(mut main: AnyPtr) -> AnyPtr {
    object!(owner, std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::constructor_3_1(main .reinterpret_cast::<std___cpp2rust_thread_main>() ));
    {
        std___cpp2rust_thread_main::run_virtual(LvalueRef::bind({
            std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__ :: operator_arrow ( LvalueRef::bind(owner .as_pointer() ) , )
        }))
    };
    return AnyPtr::default();
}
pub fn operator_eq_61(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return a.thread_ == b.thread_;
}
pub fn operator_ne_62(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({ operator_eq_61(a, b) });
}
pub fn operator_lt_63(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return a.thread_ < b.thread_;
}
pub fn operator_gt_64(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return { operator_lt_63(b, a) };
}
pub fn operator_le_65(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({ operator_lt_63(b, a) });
}
pub fn operator_ge_66(mut a: std_thread_id, mut b: std_thread_id) -> bool {
    return !({ operator_lt_63(a, b) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_thread_id {
    #[offset(0)]
    thread_: u64,
}
impl std_thread_id {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut thread: u64) {
        field!(this, thread_).write(thread);
    }
}
impl Default for std_thread_id {
    fn default() -> Self {
        { std_thread_id { thread_: 0_u64 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_thread {
    #[offset(0)]
    #[byte_size(8)]
    id_: std_thread_id,
}
impl std_thread {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_thread>) {
        let other = other.as_pointer();
        field!(this, id_).write(<std_thread_id>::default());
        {
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_thread>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, id_)).bind_lvalue(),
            (field_ptr!(other, id_)).bind_lvalue(),
        );
    }
    pub fn joinable(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ operator_eq_61(field!(this, id_).read(), <std_thread_id>::default()) });
    }
    pub fn join(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_59(if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
                libcc2rs::c_pthread_join(
                    field!(field!(this, id_), thread_).read(),
                    Ptr::<AnyPtr>::null(),
                )
            } else {
                libc::EINVAL
            })
        };
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn detach(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            __cpp2rust_check_thread_59(if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
                libcc2rs::c_pthread_detach(field!(field!(this, id_), thread_).read())
            } else {
                libc::EINVAL
            })
        };
        let __rhs = <std_thread_id>::default();
        field!(this, id_).write(__rhs);
    }
    pub fn get_id(this: LvalueRef<Const<Self>>) -> std_thread_id {
        let this = this.const_cast();
        return field!(this, id_).read();
    }
    pub fn native_handle(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        return field!(field!(this, id_), thread_).read();
    }
    pub fn hardware_concurrency() -> u32 {
        return (libcc2rs::c_sysconf((84_u32) as i32)) as u32;
    }
}
impl Destructible for std_thread {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
            libcc2rs::terminate();
        }
    }
}
impl MoveAssignable for std_thread {
    fn move_assign(this: LvalueRef<Self>, other: RvalueRef<std_thread>) -> LvalueRef<std_thread> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { std_thread::joinable(LvalueRef::bind(this.clone())) } {
            libcc2rs::terminate();
        }
        ({
            std_thread::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_thread {
    fn default() -> Self {
        {
            std_thread {
                id_: <std_thread_id>::default(),
            }
        }
    }
}
pub type std_future_errc = i32;
pub const std_future_errc_future_already_retrieved: std_future_errc = 1;
pub const std_future_errc_promise_already_satisfied: std_future_errc = 2;
pub const std_future_errc_no_state: std_future_errc = 3;
pub const std_future_errc_broken_promise: std_future_errc = 4;
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(8)]
pub struct std___cpp2rust_future_category {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std_error_category,
}
impl std___cpp2rust_future_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_category>(c"St26__cpp2rust_future_category"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_category>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_category>(offset_of_field!(
                std___cpp2rust_future_category,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| {
            std___cpp2rust_future_category::name(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<std___cpp2rust_future_category>(
                    offset_of_field!(std___cpp2rust_future_category, __base),
                ),
            ))
        },
        message: |__this, __a0, __a1| {
            std___cpp2rust_future_category::message(
                LvalueRef::bind(
                    (__this.const_cast()).derived_ptr::<std___cpp2rust_future_category>(
                        offset_of_field!(std___cpp2rust_future_category, __base),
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
    pub fn name_virtual(this: LvalueRef<Const<std___cpp2rust_future_category>>) -> Ptr<i8> {
        std_error_category::name_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_future_category>>,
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
impl std___cpp2rust_future_category {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_category>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_category>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_category {
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return Ptr::<i8>::from_string_literal(b"future");
    }
    pub fn message(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>, mut code: i32) {
        let this = this.const_cast();
        'switch: {
            match { (code) as std_future_errc } {
                __v if __v == std_future_errc_broken_promise => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Broken promise")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_future_already_retrieved => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Future already retrieved"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_promise_already_satisfied => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"Promise already satisfied"))
                                .to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                __v if __v == std_future_errc_no_state => {
                    __return.write({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"No associated state")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    });
                    return;
                }
                _ => {}
            }
        };
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"Unknown error")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_error_category::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_category::__VTABLE_0));
    }
}
pub fn future_category_67() -> LvalueRef<Const<std_error_category>> {
    let _ = category_68.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_68.with(|v| v.as_pointer()), __base));
}
pub fn make_error_code_69(mut e: std_future_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            e as i32,
            LvalueRef::bind(({ future_category_67() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_future_error {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_logic_error,
    #[offset(40)]
    #[byte_size(16)]
    code_: std_error_code,
}
impl std_future_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_future_error>(c"St12future_error"),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_future_error>() {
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
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_future_error>(offset_of_field!(std_future_error, __base));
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
impl std_future_error {
    fn delete_virtual(__p: Ptr<std_future_error>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_future_error {
    fn destroy_virtual(this: LvalueRef<std_future_error>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_future_error {
    pub fn constructor_1(this: Ptr<Self>, mut e: std_future_errc) {
        {
            temporary!(__tmp_24: Value<std_error_code > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_22: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_logic_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_22 = Rc::new(RefCell::new({
                        let mut __s =
                            (Ptr::<i8>::from_string_literal(b"std::future_error: ")).to_c_bytes();
                        __s.extend_from_slice(
                            &(*temporary!(__tmp_23, {
                                std_error_code::message(
                                    LvalueRef::bind(temporary!(
                                        __tmp_24 =
                                            Rc::new(RefCell::new({ make_error_code_69(e,) }))
                                    )),
                                    __tmp_23.as_pointer(),
                                )
                            })
                            .upgrade()
                            .deref()),
                        );
                        __s
                    }))
                )),
            )
        };
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write({ make_error_code_69(e) });
    }
    pub fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, code_));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_future_error>>) {
        let _a0 = _a0.const_cast();
        std_logic_error::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write(field!(_a0, code_).cloned());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_future_error>) {
        let _a0 = _a0.as_pointer();
        std_logic_error::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(this, __base), __base), __vptr)
            .write(VPtr::new(&std_future_error::__VTABLE_0));
        field!(this, code_).write({ (*_a0.upgrade().deref()).code_.clone() });
    }
}
pub type std_future_status = i32;
pub const std_future_status_ready: std_future_status = 0;
pub const std_future_status_timeout: std_future_status = 1;
pub const std_future_status_deferred: std_future_status = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_int_,
}
impl std_future_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_future_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_int_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
impl MoveAssignable for std_future_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_future_int_>,
    ) -> LvalueRef<std_future_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        assign!(
            *field_ptr!(field_ptr!(this, __base), state_) =
                RvalueRef(*field_ptr!(field_ptr!(other, __base), state_))
        );
        return LvalueRef::bind((this).clone());
    }
}
impl Default for std_future_int_ {
    fn default() -> Self {
        {
            std_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_shared_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_future_int_,
}
impl std_shared_future_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_shared_future_int_>>) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_future_int_::constructor_4(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_shared_future_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_future_int_::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
}
impl Default for std_shared_future_int_ {
    fn default() -> Self {
        {
            std_shared_future_int_ {
                __base: <std___cpp2rust_future_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_promise_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_promise_int_,
}
impl std_promise_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_promise_int_::constructor_1(field_ptr!(this, __base));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std_promise_int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_promise_int_::constructor_2(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_promise_int_>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std_shared_ptr_std___cpp2rust_future_state_int__::swap(
                LvalueRef::bind(field_ptr!(field_ptr!(this, __base), state_)),
                LvalueRef::bind(field_ptr!(field_ptr!(other, __base), state_)),
            )
        };
    }
}
impl MoveAssignable for std_promise_int_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_promise_int_>,
    ) -> LvalueRef<std_promise_int_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_25: Value<std_promise_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_promise_int_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_25,
                        std_promise_int_::constructor_2(
                            __tmp_25.as_pointer(),
                            RvalueRef::bind((other).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(112)]
pub struct std___cpp2rust_future_base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_future_base_VTable>,
    #[offset(8)]
    #[byte_size(40)]
    mutex_: std_mutex,
    #[offset(48)]
    #[byte_size(48)]
    cond_: std_condition_variable,
    #[offset(96)]
    #[byte_size(8)]
    exception_: ExceptionPtr,
    #[offset(104)]
    claimed_: bool,
    #[offset(105)]
    ready_: bool,
    #[offset(106)]
    retrieved_: bool,
}
pub struct std___cpp2rust_future_base_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___cpp2rust_future_base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_future_base>),
    pub __destroy: fn(Ptr<std___cpp2rust_future_base>),
    pub is_deferred: fn(LvalueRef<Const<std___cpp2rust_future_base>>) -> bool,
    pub complete: fn(LvalueRef<std___cpp2rust_future_base>),
}
impl std___cpp2rust_future_base {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_base>(c"St22__cpp2rust_future_base"),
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
        is_deferred: |__this| {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
        },
        complete: |__this| {
            std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
        },
    };
    pub fn is_deferred_virtual(this: LvalueRef<Const<std___cpp2rust_future_base>>) -> bool {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().is_deferred;
        __f(this)
    }
    pub fn complete_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().complete;
        __f(this)
    }
}
impl std___cpp2rust_future_base {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_base {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        std_mutex::constructor_1(field_ptr!(this, mutex_));
        std_condition_variable::constructor_1(field_ptr!(this, cond_));
        field!(this, exception_).write(ExceptionPtr::default());
        field!(this, claimed_).write(false);
        field!(this, ready_).write(false);
        field!(this, retrieved_).write(false);
    }
    pub fn is_deferred(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn complete(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn wait(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_future_base::complete_virtual(LvalueRef::bind(this.clone()))
        };
        object!(
            lock,
            std_unique_lock_std_mutex_::constructor_2(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        'loop_: while !(field!(this, ready_).read()) {
            {
                std_condition_variable::wait(
                    LvalueRef::bind(field_ptr!(this, cond_)),
                    LvalueRef::bind(lock.as_pointer()),
                )
            };
        }
    }
    pub fn claim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if field!(this, claimed_).read() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(
                        __p.clone(),
                        std_future_errc_promise_already_satisfied,
                    );
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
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
        field!(this, claimed_).write(true);
    }
    pub fn check_unclaimed(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if field!(this, claimed_).read() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(
                        __p.clone(),
                        std_future_errc_promise_already_satisfied,
                    );
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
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
    }
    pub fn unclaim(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        field!(this, claimed_).write(false);
    }
    pub fn finish(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        field!(this, ready_).write(true);
        {
            std_condition_variable::notify_all(LvalueRef::bind(field_ptr!(this, cond_)))
        };
    }
    pub fn set_exception(this: LvalueRef<Self>, exception: ExceptionPtr) {
        let this = this.as_pointer();
        let exception: Value<ExceptionPtr> = Rc::new(RefCell::new(exception));
        {
            std___cpp2rust_future_base::claim(LvalueRef::bind(this.clone()))
        };
        {
            field!(this, exception_).write({ ::std::mem::take(&mut (*exception.borrow_mut())) });
        };
    }
    pub fn abandon(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            object!(
                lock,
                std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
            );
            if field!(this, claimed_).read() {
                return;
            }
            field!(this, claimed_).write(true);
        }
        {
            temporary!(__tmp_27: Value<std_future_error > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_26: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (temporary!(
                __tmp_26 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_27,
                        std_future_error::constructor_1(
                            __tmp_27.as_pointer(),
                            std_future_errc_broken_promise
                        )
                    );
                    make_exception_ptr_70(ParameterObject::bind(__tmp_27.as_pointer()))
                }))
            ))
            .with_mut(|__b0| {
                field!(this, exception_).write(::std::mem::take(__b0));
            })
        };
        {
            std___cpp2rust_future_base::finish(LvalueRef::bind(this.clone()))
        };
    }
    pub fn retrieve(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        object!(
            lock,
            std_lock_guard_std_mutex_::constructor_1(LvalueRef::bind(field_ptr!(this, mutex_)))
        );
        if field!(this, retrieved_).read() {
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                    std_future_error::constructor_1(
                        __p.clone(),
                        std_future_errc_future_already_retrieved,
                    );
                    __p
                },
                "future_error",
                [
                    ("St12future_error", |__p| Box::new(__p)),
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
        field!(this, retrieved_).write(true);
    }
    pub fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if {
            temporary!(__tmp_28: Value<ExceptionPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ((*this.upgrade().deref()).exception_)
                != (*temporary!(__tmp_28 = Rc::new(RefCell::new(ExceptionPtr::default())))
                    .upgrade()
                    .deref())
        } {
            libcc2rs::rethrow_exception(field!(this, exception_).cloned());
        }
    }
}
impl Destructible for std___cpp2rust_future_base {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_future_base::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, cond_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, mutex_)));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(120)]
pub struct std___cpp2rust_future_state_int_ {
    #[offset(0)]
    #[byte_size(112)]
    pub __base: std___cpp2rust_future_base,
    #[offset(112)]
    #[byte_size(8)]
    value_: std_unique_ptr_int__std_default_delete_int__,
}
impl std___cpp2rust_future_state_int_ {
    const __VTABLE_0: std___cpp2rust_future_base_VTable = std___cpp2rust_future_base_VTable {
        __type: TypeInfo::of::<std___cpp2rust_future_state_int_>(c"St23__cpp2rust_future_stateIiE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_future_state_int_>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___cpp2rust_future_state_int_>(offset_of_field!(
                std___cpp2rust_future_state_int_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        is_deferred: |__this| {
            std___cpp2rust_future_base::is_deferred(LvalueRef::bind(__this.const_cast()))
        },
        complete: |__this| {
            std___cpp2rust_future_base::complete(LvalueRef::bind(__this.as_pointer()))
        },
    };
}
impl std___cpp2rust_future_state_int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_future_state_int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_future_state_int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_future_state_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_future_base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr)
            .write(VPtr::new(&std___cpp2rust_future_state_int_::__VTABLE_0));
        std_unique_ptr_int__std_default_delete_int__::construct(field_ptr!(this, value_));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_future_int_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_future_int_ {
    fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_future_int_>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_9(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_future_int_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_11(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
}
impl Default for std___cpp2rust_future_int_ {
    fn default() -> Self {
        {
            std___cpp2rust_future_int_ {
                state_: <std_shared_ptr_std___cpp2rust_future_state_int__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_promise_int_ {
    #[offset(0)]
    #[byte_size(16)]
    state_: std_shared_ptr_std___cpp2rust_future_state_int__,
}
impl std___cpp2rust_promise_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        {
            make_shared_57(field_ptr!(this, state_))
        };
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_promise_int_>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_std___cpp2rust_future_state_int__::constructor_11(
            field_ptr!(this, state_),
            RvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
}
impl Destructible for std___cpp2rust_promise_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if {
            operator_ne_58(
                LvalueRef::bind(field_ptr!(this, state_)),
                Ptr::<()>::null().to_any(),
            )
        } {
            {
                std___cpp2rust_future_base::abandon(LvalueRef::bind(field_ptr!(
                    {
                        std_shared_ptr_std___cpp2rust_future_state_int__::operator_arrow(
                            LvalueRef::bind(field_ptr!(this, state_)),
                        )
                    },
                    __base
                )))
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, state_)));
    }
}
libcc2rs::shared_static!(
    static category_68: Value<std___cpp2rust_future_category> = {
        let __static: Value<std___cpp2rust_future_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_future_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_future_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_68.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_int__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_71(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_72(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_73(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_26(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_29: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(  { std_list_int__std_allocator_int__::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std_list_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_list_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            }
        };
    }
    pub fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_list_int__std_allocator_int__>) {
        let other = other.as_pointer();
        field!(this, end_).write(field!(other, end_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        let __rhs = Ptr::alloc(<std___cpp2rust_list_link>::default());
        field!(other, end_).write(__rhs);
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind((other).clone()))
        };
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                field!(this, end_).cloned(),
                ({
                    std_list_int__std_allocator_int__::__new_75_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
    }
    pub fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut next: Ptr<std___cpp2rust_list_link> = field!(position.__link_, next).cloned();
        {
            std_list_int__std_allocator_int__::__delete(LvalueRef::bind(this.clone()), {
                std_list_int__std_allocator_int__::__unlink(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                )
            })
        };
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (next).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn erase_55(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while {
            operator_ne_72(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                temporary!(__tmp_31: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_30: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                MoveAssignable::move_assign(
                    (first.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_30,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __tmp_30.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_31 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::erase_54(
                                        LvalueRef::bind(this.clone()),
                                        { (*first.borrow()).clone() },
                                    )
                                }))
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_pointer()
            };
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(__v.as_pointer(), {
                (*last.borrow()).__link_.clone()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_int__std_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                            std___cpp2rust_list_node_int_,
                            __base
                        ))
                    }),
                )
            };
            link = (next).clone();
        }
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_24(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_29(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            swap(
                (field_ptr!(this, end_)).bind_lvalue(),
                (field_ptr!(other, end_)).bind_lvalue(),
            );
            swap(
                ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let position: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::begin_19(LvalueRef::bind((other).clone()))
                }));
            'loop_: while {
                temporary!(__tmp_32: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_32 = Rc::new(RefCell::new({
                            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                (other).clone(),
                            ))
                        }))
                    );
                    operator_ne_73(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_32.as_pointer()),
                    )
                }
            } {
                'for_body: {
                    {
                        std_list_int__std_allocator_int__::push_back_45(
                            LvalueRef::bind(this.clone()),
                            RvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_int__false_::operator_deref(
                                        LvalueRef::bind(position.as_pointer()),
                                    )
                                })
                                .as_pointer(),
                            ),
                        )
                    };
                }
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind((other).clone())) });
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, end_).cloned(), next).write(field!(this, end_).cloned());
        field!(field!(this, end_).cloned(), previous).write(field!(this, end_).cloned());
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        field!(field!(link, previous).cloned(), next).write(field!(link, next).cloned());
        field!(field!(link, next).cloned(), previous).write(field!(link, previous).cloned());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        });
    }
    pub fn assign_15_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone()))
        }));
        'loop_: while {
            temporary!(__tmp_33: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_33 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone()))
                    }))
                );
                operator_ne_73(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_33.as_pointer()),
                )
            }) && ({
                operator_ne_72(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            })
        } {
            let __rhs = ({
                std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read();
            ({
                std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer()
            .write(__rhs);
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                position.as_pointer(),
            ));
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        if {
            operator_eq_71(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                temporary!(__tmp_34: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_int__std_allocator_int__::erase_55(
                        LvalueRef::bind(this.clone()),
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(position.as_pointer()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_34 = Rc::new(RefCell::new({
                                        std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                            this.clone(),
                                        ))
                                    }))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                }
            };
        } else {
            {
                temporary!(__tmp_35: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_35 = Rc::new(RefCell::new(  { std_list_int__std_allocator_int__::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { ( *first.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , )
                }
            };
        }
    }
    pub fn insert_52_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while {
            operator_ne_72(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__new_75_const_int_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_int__true_::operator_deref(
                                        LvalueRef::bind(first.as_pointer()),
                                    )
                                })
                                .const_cast(),
                            ),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_16(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_node_17(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_38(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
                };
            }
            ({
                __cpp2rust_copy_allocator_40(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            {
                std_list_int__std_allocator_int__::assign_15_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) ,   { std_list_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_list_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
            };
            if {
                __cpp2rust_takes_memory_32(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_35(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                swap(
                    (field_ptr!(this, end_)).bind_lvalue(),
                    (field_ptr!(other, end_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                {
                    std_list_int__std_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_int__int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_tree_node_std_pair_const_int__int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    #[byte_size(8)]
    pub value: (Value<i32>, Value<i32>),
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_node_int_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    pub value: i32,
}
pub fn __cpp2rust_tree_next_74(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, right).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if { field!(link, right).cloned() } != { (parent).clone() } {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_75(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (field!(link, red).read())
        && (((field!(link, parent).cloned()).is_null())
            || ({ field!(field!(link, parent).cloned(), parent).cloned() } == { (link).clone() }))
    {
        return field!(link, right).cloned();
    }
    if !((field!(link, left).cloned()).is_null()) {
        link = field!(link, left).cloned();
        'loop_: while !((field!(link, right).cloned()).is_null()) {
            link = field!(link, right).cloned();
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_76(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((to).clone());
    } else if { (from).clone() } == { field!(parent, left).cloned() } {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_77(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_76((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_78(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_76((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_79(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if { (parent).clone() } == { field!(header, left).cloned() } {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if { (parent).clone() } == { field!(header, right).cloned() } {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool = { (parent).clone() } == { field!(grandparent, left).cloned() };
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            field!(grandparent, right).cloned()
        } else {
            field!(grandparent, left).cloned()
        };
        if (!((uncle).is_null())) && (field!(uncle, red).read()) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if { (link).clone() } == { field!(parent, right).cloned() } {
                {
                    __cpp2rust_tree_rotate_left_77((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_78((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_78((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_77((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_74(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_74(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                    std___cpp2rust_tree_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_74(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_74(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
pub fn operator_ne_80(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_81(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<i32>, Value<i32>)>,
}
impl std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_25 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_36: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_36 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_80 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_36.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_37: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_75 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_79 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_int__int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_38: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_38,   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_38.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__new_77_const_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_int__int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_const_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<i32>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_39 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_26 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_81_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_39: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_39 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_81 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_39.as_pointer() ) , ) }   } { 'for_body: {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_75 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_79 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_40: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_40,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_40.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_40 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_int__int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_int_,
}
impl std_map_int__int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_ , }
impl std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_less_int___std_allocator_std_pair_const_int__int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
}
pub fn __cpp2rust_construct_82(object: LvalueRef<Vec<i8>>, args: LvalueRef<Const<Vec<i8>>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn __cpp2rust_construct_83(object: LvalueRef<Vec<i8>>, args: RvalueRef<Vec<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn __cpp2rust_construct_84(object: LvalueRef<i32>, args: LvalueRef<Const<i32>>) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_85(object: LvalueRef<i32>, args: RvalueRef<i32>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn __cpp2rust_construct_86(
    object: LvalueRef<CxxVector<i32>>,
    args: LvalueRef<Const<CxxVector<i32>>>,
) {
    let object = object.as_pointer();
    let args = args.const_cast();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<CxxVector<i32>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn __cpp2rust_construct_87(object: LvalueRef<CxxVector<i32>>, args: RvalueRef<CxxVector<i32>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        let __p = (((object).clone()).to_any()).reinterpret_cast::<CxxVector<i32>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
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
libcc2rs::shared_static!(
    static trivial__89: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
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
}
libcc2rs::shared_static!(
    static trivial__92: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_optional_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std_cpp2rust_optional_storage_std_basic_string_char___false_,
}
impl std_optional_std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_1(field_ptr!(
            this, __base
        ));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    ) {
        let other = other.const_cast();
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_1(field_ptr!(
            this, __base
        ));
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional_std_basic_string_char__::construct_36_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_91::value_(field_ptr!(field_ptr!(other , __base) , anon_91) ) ).clone() ) , )
            };
        }
    }
    pub fn constructor_5(this: Ptr<Self>, other: RvalueRef<std_optional_std_basic_string_char__>) {
        let other = other.as_pointer();
        std_cpp2rust_optional_storage_std_basic_string_char___false_::constructor_1(field_ptr!(
            this, __base
        ));
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional_std_basic_string_char__::construct_36_class_std_basic_string_char_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_91::value_(field_ptr!(field_ptr!(other, __base), anon_91))).clone(),
                    ),
                )
            };
        }
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_91::value_(field_ptr!(field_ptr!(this, __base), anon_91))).clone(),
            ));
        }
    }
    fn construct_36_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_82(
                LvalueRef::bind(
                    (anon_91::value_(field_ptr!(field_ptr!(this, __base), anon_91))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
    fn construct_36_class_std_basic_string_char_(this: LvalueRef<Self>, args: RvalueRef<Vec<i8>>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_83(
                LvalueRef::bind(
                    (anon_91::value_(field_ptr!(field_ptr!(this, __base), anon_91))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl CopyAssignable for std_optional_std_basic_string_char__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_optional_std_basic_string_char__>>,
    ) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if !({ (*other.upgrade().deref()).__base.has_value_ }) {
            {
                std_optional_std_basic_string_char__::reset(LvalueRef::bind(this.clone()))
            };
        } else if field!(field!(this, __base), has_value_).read() {
            {
                anon_91::value_(field_ptr!(field_ptr!(this, __base), anon_91)).write({
                    (*anon_91::value_(field_ptr!(field_ptr!(other, __base), anon_91))
                        .upgrade()
                        .deref())
                    .clone()
                });
            };
        } else {
            {
                std_optional_std_basic_string_char__::construct_36_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_91::value_(field_ptr!(field_ptr!(other , __base) , anon_91) ) ).clone() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_optional_std_basic_string_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_std_basic_string_char__>,
    ) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if !({ (*other.upgrade().deref()).__base.has_value_ }) {
            {
                std_optional_std_basic_string_char__::reset(LvalueRef::bind(this.clone()))
            };
        } else if field!(field!(this, __base), has_value_).read() {
            {
                anon_91::value_(field_ptr!(field_ptr!(this, __base), anon_91)).write(
                    anon_91::value_(field_ptr!(field_ptr!(other, __base), anon_91))
                        .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
            };
        } else {
            {
                std_optional_std_basic_string_char__::construct_36_class_std_basic_string_char_(
                    LvalueRef::bind(this.clone()),
                    RvalueRef::bind(
                        (anon_91::value_(field_ptr!(field_ptr!(other, __base), anon_91))).clone(),
                    ),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
libcc2rs::shared_static!(
    static trivial__95: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_optional_double_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std_cpp2rust_optional_storage_double__true_,
}
impl std_optional_double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_double__true_::constructor_1(field_ptr!(this, __base));
    }
}
libcc2rs::shared_static!(
    static trivial__98: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std_optional_char_ {
    #[offset(0)]
    #[byte_size(2)]
    pub __base: std_cpp2rust_optional_storage_char__true_,
}
impl std_optional_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_char__true_::constructor_1(field_ptr!(this, __base));
    }
}
libcc2rs::shared_static!(
    static trivial__101: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(32)]
pub struct std_optional_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_,
}
impl std_optional_std_vector_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_::constructor_1(
            field_ptr!(this, __base),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_optional_std_vector_int__std_allocator_int___>>,
    ) {
        let other = other.const_cast();
        std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_::constructor_1(
            field_ptr!(this, __base),
        );
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional_std_vector_int__std_allocator_int___::construct_36_const_class_std_vector_int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_100::value_(field_ptr!(field_ptr!(other , __base) , anon_100) ) ).clone() ) , )
            };
        }
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        other: RvalueRef<std_optional_std_vector_int__std_allocator_int___>,
    ) {
        let other = other.as_pointer();
        std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_::constructor_1(
            field_ptr!(this, __base),
        );
        if { (*other.upgrade().deref()).__base.has_value_ } {
            {
                std_optional_std_vector_int__std_allocator_int___::construct_36_class_std_vector_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (anon_100::value_(field_ptr!(field_ptr!(other , __base) , anon_100) ) ).clone() ) , )
            };
        }
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(field!(this, __base), has_value_).read() {
            field!(field!(this, __base), has_value_).write(false);
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_100::value_(field_ptr!(field_ptr!(this, __base), anon_100))).clone(),
            ));
        }
    }
    fn construct_36_const_class_std_vector_int__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<CxxVector<i32>>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_86(
                LvalueRef::bind(
                    (anon_100::value_(field_ptr!(field_ptr!(this, __base), anon_100))).clone(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
    fn construct_36_class_std_vector_int_(this: LvalueRef<Self>, args: RvalueRef<CxxVector<i32>>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_87(
                LvalueRef::bind(
                    (anon_100::value_(field_ptr!(field_ptr!(this, __base), anon_100))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), has_value_).write(true);
    }
}
impl CopyAssignable for std_optional_std_vector_int__std_allocator_int___ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_optional_std_vector_int__std_allocator_int___>>,
    ) -> LvalueRef<std_optional_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if !({ (*other.upgrade().deref()).__base.has_value_ }) {
            {
                std_optional_std_vector_int__std_allocator_int___::reset(LvalueRef::bind(
                    this.clone(),
                ))
            };
        } else if field!(field!(this, __base), has_value_).read() {
            CopyAssignable::copy_assign(
                ((anon_100::value_(field_ptr!(field_ptr!(this, __base), anon_100))).clone())
                    .bind_lvalue(),
                ((anon_100::value_(field_ptr!(field_ptr!(other, __base), anon_100))).clone())
                    .bind_lvalue_const(),
            )
            .as_pointer();
        } else {
            {
                std_optional_std_vector_int__std_allocator_int___::construct_36_const_class_std_vector_int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_100::value_(field_ptr!(field_ptr!(other , __base) , anon_100) ) ).clone() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_optional_std_vector_int__std_allocator_int___ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_optional_std_vector_int__std_allocator_int___>,
    ) -> LvalueRef<std_optional_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if !({ (*other.upgrade().deref()).__base.has_value_ }) {
            {
                std_optional_std_vector_int__std_allocator_int___::reset(LvalueRef::bind(
                    this.clone(),
                ))
            };
        } else if field!(field!(this, __base), has_value_).read() {
            MoveAssignable::move_assign(
                ((anon_100::value_(field_ptr!(field_ptr!(this, __base), anon_100))).clone())
                    .bind_lvalue(),
                ((anon_100::value_(field_ptr!(field_ptr!(other, __base), anon_100))).clone())
                    .bind_rvalue(),
            )
            .as_pointer();
        } else {
            {
                std_optional_std_vector_int__std_allocator_int___::construct_36_class_std_vector_int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (anon_100::value_(field_ptr!(field_ptr!(other , __base) , anon_100) ) ).clone() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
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
libcc2rs::shared_static!(
    pub static cpp2rust_is_trivial_optional_90: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
libcc2rs::shared_static!(
    pub static cpp2rust_is_trivial_optional_93: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
libcc2rs::shared_static!(
    pub static cpp2rust_is_trivial_optional_96: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
libcc2rs::shared_static!(
    pub static cpp2rust_is_trivial_optional_99: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
libcc2rs::shared_static!(
    pub static cpp2rust_is_trivial_optional_102: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_88 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_88 {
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
    pub anon_88: anon_88,
    #[offset(4)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_88).write({
            let __u: Value<anon_88> =
                Rc::new(RefCell::new(<anon_88 as ZeroInitialization>::zero_init()));
            anon_88::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_91 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub value_: Vec<i8>,
}
impl anon_91 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_91 {
    fn default() -> Self {
        <anon_91 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    #[offset(0)]
    #[byte_size(32)]
    pub anon_91: anon_91,
    #[offset(32)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_91).write({
            let __u: Value<anon_91> =
                Rc::new(RefCell::new(<anon_91 as ZeroInitialization>::zero_init()));
            anon_91::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_std_basic_string_char___false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_91::value_(field_ptr!(this, anon_91))).clone(),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_91)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_94 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_94 {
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
    pub anon_94: anon_94,
    #[offset(8)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_double__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_94).write({
            let __u: Value<anon_94> =
                Rc::new(RefCell::new(<anon_94 as ZeroInitialization>::zero_init()));
            anon_94::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct anon_97 {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl anon_97 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct std_cpp2rust_optional_storage_char__true_ {
    #[offset(0)]
    #[byte_size(1)]
    pub anon_97: anon_97,
    #[offset(1)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_char__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_97).write({
            let __u: Value<anon_97> =
                Rc::new(RefCell::new(<anon_97 as ZeroInitialization>::zero_init()));
            anon_97::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct anon_100 {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(24)]
    pub value_: CxxVector<i32>,
}
impl anon_100 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<CxxVector<i32>> {
        field_ptr!(this, value_)
    }
}
impl Default for anon_100 {
    fn default() -> Self {
        <anon_100 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    #[offset(0)]
    #[byte_size(24)]
    pub anon_100: anon_100,
    #[offset(24)]
    pub has_value_: bool,
}
impl std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, anon_100).write({
            let __u: Value<anon_100> =
                Rc::new(RefCell::new(<anon_100 as ZeroInitialization>::zero_init()));
            anon_100::none_(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
        field!(this, has_value_).write(false);
    }
}
impl Destructible for std_cpp2rust_optional_storage_std_vector_int__std_allocator_int____false_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, has_value_).read() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_100::value_(field_ptr!(this, anon_100))).clone(),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_100)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_int__std_less_int___std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
}
libcc2rs::shared_static!(
    pub static variant_npos_128: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_variant_int__std_basic_string_char__ {
    pub fn construct(this: Ptr<Self>) {
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_0.with(|rc| *rc.borrow()),
        );
    }
}
libcc2rs::shared_static!(
    static __trivial_129: Value<bool> = Rc::new(RefCell::new((true) && (false)));
);
libcc2rs::shared_static!(
    static __copies_132: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_135: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_138: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_141: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_variant_int__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___cpp2rust_variant_storage_false__int__std_basic_string_char__,
}
impl std_variant_int__std_basic_string_char__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let other = other.const_cast();
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_1(
            field_ptr!(this, __base),
        );
        {
            std_variant_int__std_basic_string_char__::__copy_20_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let other = other.as_pointer();
        std___cpp2rust_variant_storage_false__int__std_basic_string_char__::constructor_1(
            field_ptr!(this, __base),
        );
        {
            std_variant_int__std_basic_string_char__::__move_21_0(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        };
    }
    pub fn emplace_12_0_const_int_ref_0(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_int__std_basic_string_char__::__construct_19_0_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((args).clone()),
                )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_144(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    pub fn emplace_12_1_class_std_basic_string_char__0(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_int__std_basic_string_char__::__construct_19_1_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args ).clone() ) , )
            };
        }
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_145(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __base),
                    __all
                )))
            })
            .as_pointer(),
        );
    }
    fn __construct_19_0_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_84(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_144(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_1_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.as_pointer();
        let args = args.const_cast();
        {
            __cpp2rust_construct_82(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_145(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __construct_19_0_int(this: LvalueRef<Self>, args: RvalueRef<i32>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_85(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_144(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(0_u64 as u8);
    }
    fn __construct_19_1_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_83(
                LvalueRef::bind(
                    ({
                        __cpp2rust_alternative_145(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), __index).write(1_u64 as u8);
    }
    fn __copy_20_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_int__std_basic_string_char__::__construct_19_0_const_int_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_146(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .const_cast(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char__::__copy_20_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_int__std_basic_string_char__::__construct_19_1_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { __cpp2rust_alternative_147 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).const_cast() ) , )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char__::__copy_20_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __copy_20_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __move_21_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 0_u64 {
                {
                    std_variant_int__std_basic_string_char__::__construct_19_0_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind(
                            ({
                                __cpp2rust_alternative_144(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .as_pointer(),
                        ),
                    )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char__::__move_21_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) == 1_u64 {
                {
                    std_variant_int__std_basic_string_char__::__construct_19_1_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { __cpp2rust_alternative_145 ( LvalueRef ::bind ( field_ptr!(field_ptr!(other , __base) , __all) ) , ) }   ).as_pointer() ) , )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char__::__move_21_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __move_21_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
    fn __emplace_copy_22_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 0_u64 {
                {
                    std_variant_int__std_basic_string_char__::__emplace_copy_22_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    std_variant_int__std_basic_string_char__::emplace_12_0_const_int_ref_0(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind(
                            ({
                                __cpp2rust_alternative_146(LvalueRef::bind(field_ptr!(
                                    field_ptr!(other, __base),
                                    __all
                                )))
                            })
                            .const_cast(),
                        ),
                    )
                };
            }
        }
    }
    fn __emplace_copy_22_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if ({ (*other.upgrade().deref()).__base.__index } as u64) != 1_u64 {
                {
                    std_variant_int__std_basic_string_char__::__emplace_copy_22_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            } else {
                {
                    temporary!(__tmp_41: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __object = this.clone();
                        temporary!(
                            __tmp_41 = Rc::new(RefCell::new(
                                (*({
                                    __cpp2rust_alternative_147(LvalueRef::bind(field_ptr!(
                                        field_ptr!(other, __base),
                                        __all
                                    )))
                                })
                                .const_cast()
                                .upgrade()
                                .deref())
                                .clone()
                            ))
                        );
                        std_variant_int__std_basic_string_char__::emplace_12_1_class_std_basic_string_char__0 ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_41.as_pointer() ) , )
                    }
                };
            }
        }
    }
    fn __emplace_copy_22_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
        }
    }
    fn __assign_23_0(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_146(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .const_cast()
                .read();
                ({
                    __cpp2rust_alternative_144(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_int__std_basic_string_char__::__assign_23_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_1(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                match (
                    ({
                        __cpp2rust_alternative_147(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .const_cast(),
                    ({
                        __cpp2rust_alternative_145(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ) {
                    (__tmp_42, __tmp_43) => {
                        __tmp_43.write({ (*__tmp_42.upgrade().deref()).clone() });
                    }
                };
            } else {
                {
                    std_variant_int__std_basic_string_char__::__assign_23_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_23_2(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {}
    }
    fn __assign_moved_24_0(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 0_u64 {
                let __rhs = ({
                    __cpp2rust_alternative_144(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __base),
                        __all
                    )))
                })
                .as_pointer()
                .read();
                ({
                    __cpp2rust_alternative_144(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __base),
                        __all
                    )))
                })
                .as_pointer()
                .write(__rhs);
            } else {
                {
                    std_variant_int__std_basic_string_char__::__assign_moved_24_1(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_1(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            if (field!(field!(this, __base), __index).read() as u64) == 1_u64 {
                match (
                    ({
                        __cpp2rust_alternative_145(LvalueRef::bind(field_ptr!(
                            field_ptr!(other, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                    ({
                        __cpp2rust_alternative_145(LvalueRef::bind(field_ptr!(
                            field_ptr!(this, __base),
                            __all
                        )))
                    })
                    .as_pointer(),
                ) {
                    (__tmp_44, __tmp_45) => {
                        __tmp_45.write(__tmp_44.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                    }
                };
            } else {
                {
                    std_variant_int__std_basic_string_char__::__assign_moved_24_2(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
    }
    fn __assign_moved_24_2(
        this: LvalueRef<Self>,
        other: LvalueRef<std_variant_int__std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {}
    }
}
impl CopyAssignable for std_variant_int__std_basic_string_char__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_variant_int__std_basic_string_char__>>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_int__std_basic_string_char__::__assign_23_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std_variant_int__std_basic_string_char__::__emplace_copy_22_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_variant_int__std_basic_string_char__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_variant_int__std_basic_string_char__>,
    ) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if { field!(field!(this, __base), __index).read() as i32 } == {
            ({ (*other.upgrade().deref()).__base.__index } as i32)
        } {
            {
                std_variant_int__std_basic_string_char__::__assign_moved_24_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        } else {
            {
                std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                    LvalueRef::bind(field_ptr!(this, __base)),
                )
            };
            {
                std_variant_int__std_basic_string_char__::__move_21_0(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl std_variant_char__short_ {
    pub fn construct_1(this: Ptr<Self>) {
        std___cpp2rust_variant_storage_true__char__short_::constructor_2_1(
            field_ptr!(this, __base),
            in_place_index_0.with(|rc| *rc.borrow()),
        );
    }
}
libcc2rs::shared_static!(
    static __trivial_148: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copies_151: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __moves_154: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
libcc2rs::shared_static!(
    static __copy_assigns_157: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
libcc2rs::shared_static!(
    static __move_assigns_160: Value<bool> = Rc::new(RefCell::new((true) && ((true) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_variant_char__short_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_variant_storage_true__char__short_,
}
impl std_variant_char__short_ {}
libcc2rs::shared_static!(
    pub static __cpp2rust_moves_into_variant_163: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_moves_into_variant_165: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_is_made_first_167: Value<bool> = Rc::new(RefCell::new(
        (false)
            || ((((false) && (32usize <= 256_usize)) || (true))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_is_made_first_171: Value<bool> = Rc::new(RefCell::new(
        (true)
            || ((((true) && (::std::mem::size_of::<i32>() <= 256_usize)) || (false))
                && (true)
                && (((true) && (true)) && ((true) && (true)))),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_unusable {}
impl std___cpp2rust_unusable {}
libcc2rs::shared_static!(
    pub static __cpp2rust_is_trivial_alternative_131: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_is_trivial_alternative_130: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_is_trivial_alternative_150: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_is_trivial_alternative_149: Value<bool> =
        Rc::new(RefCell::new((true) && (true) && (true) && (true) && (true)));
);
impl std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_) {
        this.write({ let __u: Value<std___cpp2rust_union_false__int__std_basic_string_char__> = Rc::new(RefCell::new(<std___cpp2rust_union_false__int__std_basic_string_char__ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__int__std_basic_string_char__::first(__u.as_pointer()).write( 0_i32 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_union_false__int__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub rest: std___cpp2rust_union_false__std_basic_string_char__,
}
impl std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false__std_basic_string_char__> {
        field_ptr!(this, rest)
    }
}
impl std___cpp2rust_union_false__int__std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({ let __u: Value<std___cpp2rust_union_false__int__std_basic_string_char__> = Rc::new(RefCell::new(<std___cpp2rust_union_false__int__std_basic_string_char__ as ZeroInitialization>::zero_init())); std___cpp2rust_union_false__int__std_basic_string_char__::none(__u.as_pointer()).write( 0_i8 ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } );
    }
}
impl Destructible for std___cpp2rust_union_false__int__std_basic_string_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct std___cpp2rust_union_false__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub first: Vec<i8>,
}
impl std___cpp2rust_union_false__std_basic_string_char__ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        field_ptr!(this, first)
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_false_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_false__std_basic_string_char__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_false_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_false_ {}
impl std___cpp2rust_union_true__char__short_ {
    pub fn construct_1(this: Ptr<Self>, mut _a0: std_in_place_index_t_0_) {
        this.write({
            let __u: Value<std___cpp2rust_union_true__char__short_> = Rc::new(RefCell::new(
                <std___cpp2rust_union_true__char__short_ as ZeroInitialization>::zero_init(),
            ));
            std___cpp2rust_union_true__char__short_::first(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(2)]
pub struct std___cpp2rust_union_true__char__short_ {
    #[offset(0)]
    #[byte_size(2)]
    #[array_len(2)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__char__short_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true__short_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__char__short_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, TriviallyCopyable, Record, Clone, ZeroInitialization)]
#[byte_size(2)]
pub struct std___cpp2rust_union_true__short_ {
    #[offset(0)]
    #[byte_size(2)]
    #[array_len(2)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true__short_ {
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn first(this: Ptr<Self>) -> Ptr<i16> {
        this.reinterpret_cast()
    }
    pub fn rest(this: Ptr<Self>) -> Ptr<std___cpp2rust_union_true_> {
        this.reinterpret_cast()
    }
}
impl std___cpp2rust_union_true__short_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(1)]
pub struct std___cpp2rust_union_true_ {
    #[offset(0)]
    #[byte_size(1)]
    #[array_len(1)]
    __bytes: Box<[u8]>,
}
impl std___cpp2rust_union_true_ {}
pub fn __cpp2rust_alternative_144(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char__>,
) -> LvalueRef<i32> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__int__std_basic_string_char__::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_145(
    all: LvalueRef<std___cpp2rust_union_false__int__std_basic_string_char__>,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_180(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__std_basic_string_char__::rest(all.clone()))
                        .clone(),
                ))
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_180(
    all: LvalueRef<std___cpp2rust_union_false__std_basic_string_char__>,
) -> LvalueRef<Vec<i8>> {
    let all = all.as_pointer();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_basic_string_char__::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_146(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char__>>,
) -> LvalueRef<Const<i32>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__int__std_basic_string_char__::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_147(
    all: LvalueRef<Const<std___cpp2rust_union_false__int__std_basic_string_char__>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            ({
                __cpp2rust_alternative_181(LvalueRef::bind(
                    (std___cpp2rust_union_false__int__std_basic_string_char__::rest(all.clone()))
                        .clone(),
                ))
            })
            .const_cast(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_alternative_181(
    all: LvalueRef<Const<std___cpp2rust_union_false__std_basic_string_char__>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let all = all.const_cast();
    {
        return LvalueRef::bind(
            (std___cpp2rust_union_false__std_basic_string_char__::first(all.clone())).clone(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_false__int__std_basic_string_char__::construct_1(
            field_ptr!(this, __all),
            index,
        );
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __all: std___cpp2rust_union_false__int__std_basic_string_char__,
    #[offset(32)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        std___cpp2rust_union_false__int__std_basic_string_char__::constructor_1(field_ptr!(
            this, __all
        ));
        field!(this, __index).write((18446744073709551615 as usize) as u8);
    }
    pub fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__destroy_7_0(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn __destroy_7_0(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 0_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                _ = ({ __cpp2rust_alternative_144(LvalueRef::bind(field_ptr!(this, __all))) })
                    .as_pointer();
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__destroy_7_1 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_1(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            if (field!(this, __index).read() as u64) == 1_u64 {
                field!(this, __index).write((18446744073709551615 as usize) as u8);
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    ({ __cpp2rust_alternative_145(LvalueRef::bind(field_ptr!(this, __all))) })
                        .as_pointer(),
                ));
            } else {
                {
                    std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__destroy_7_2 ( LvalueRef::bind(this.clone()) , )
                };
            }
        }
    }
    pub fn __destroy_7_2(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {}
    }
}
impl Destructible for std___cpp2rust_variant_storage_false__int__std_basic_string_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___cpp2rust_variant_storage_false__int__std_basic_string_char__::__reset(
                LvalueRef::bind(this.clone()),
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __all)));
    }
}
impl std___cpp2rust_variant_storage_true__char__short_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut index: std_in_place_index_t_0_) {
        std___cpp2rust_union_true__char__short_::construct_1(field_ptr!(this, __all), index);
        field!(this, __index).write(0_u64 as u8);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_variant_storage_true__char__short_ {
    #[offset(0)]
    #[byte_size(2)]
    pub __all: std___cpp2rust_union_true__char__short_,
    #[offset(2)]
    pub __index: u8,
}
impl std___cpp2rust_variant_storage_true__char__short_ {}
impl std_variant_int__std_basic_string_char__ {}
impl std_variant_char__short_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Slot__lambda_at_sizes_of_library_objects_cpp_87_14__ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub buf: Box<[u8]>,
    #[offset(16)]
    pub guard: u8,
}
impl Slot__lambda_at_sizes_of_library_objects_cpp_87_14__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn() -> f64>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<FnPtr<fn() -> f64>>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({
            Slot__lambda_at_sizes_of_library_objects_cpp_87_14__::get(LvalueRef::bind(this.clone()))
        })
        .as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1_class__lambda_at_sizes_of_library_objects_cpp_87_14__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<FnPtr<fn() -> f64>>,
    ) -> LvalueRef<FnPtr<fn() -> f64>> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        return LvalueRef::bind({
            let __p =
                ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<FnPtr<fn() -> f64>>();
            (__p.clone()).write((*a.upgrade().deref()).copy_from());
            __p
        });
    }
}
impl Default for Slot__lambda_at_sizes_of_library_objects_cpp_87_14__ {
    fn default() -> Self {
        {
            Slot__lambda_at_sizes_of_library_objects_cpp_87_14__ {
                buf: (0..16).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Slot__lambda_at_sizes_of_library_objects_cpp_93_12__ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub buf: Box<[u8]>,
    #[offset(8)]
    pub guard: u8,
}
impl Slot__lambda_at_sizes_of_library_objects_cpp_93_12__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn() -> i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<FnPtr<fn() -> i32>>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({
            Slot__lambda_at_sizes_of_library_objects_cpp_93_12__::get(LvalueRef::bind(this.clone()))
        })
        .as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1_class__lambda_at_sizes_of_library_objects_cpp_93_12__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<FnPtr<fn() -> i32>>,
    ) -> LvalueRef<FnPtr<fn() -> i32>> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        return LvalueRef::bind({
            let __p =
                ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<FnPtr<fn() -> i32>>();
            (__p.clone()).write((*a.upgrade().deref()).copy_from());
            __p
        });
    }
}
impl Default for Slot__lambda_at_sizes_of_library_objects_cpp_93_12__ {
    fn default() -> Self {
        {
            Slot__lambda_at_sizes_of_library_objects_cpp_93_12__ {
                buf: (0..8).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct Slot_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    pub buf: Box<[u8]>,
    #[offset(32)]
    pub guard: u8,
}
impl Slot_std_basic_string_char__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, buf).reinterpret_cast::<Vec<i8>>());
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({ Slot_std_basic_string_char__::get(LvalueRef::bind(this.clone())) }).as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(vec![0]);
            __p
        });
    }
}
impl Default for Slot_std_basic_string_char__ {
    fn default() -> Self {
        {
            Slot_std_basic_string_char__ {
                buf: (0..32).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    pub buf: Box<[u8]>,
    #[offset(32)]
    pub guard: u8,
}
impl Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( array_field_ptr!(this , buf) .reinterpret_cast::<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>() ) ;
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ as Destructible>::destroy ( LvalueRef::bind((  { Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::get ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ) , )
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this , buf) ).to_any() ).reinterpret_cast::<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >();
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(__p.clone()) ;
            __p
        });
    }
}
impl Default for Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    fn default() -> Self {
        {
            Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
                buf: (0..32).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct Slot_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    pub buf: Box<[u8]>,
    #[offset(24)]
    pub guard: u8,
}
impl Slot_std_vector_int__std_allocator_int___ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, buf).reinterpret_cast::<CxxVector<i32>>());
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({ Slot_std_vector_int__std_allocator_int___::get(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<CxxVector<i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<CxxVector<i32>>();
            CxxVector::construct(__p.clone(), ());
            __p
        });
    }
}
impl Default for Slot_std_vector_int__std_allocator_int___ {
    fn default() -> Self {
        {
            Slot_std_vector_int__std_allocator_int___ {
                buf: (0..24).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct Slot_std_vector_bool__std_allocator_bool___ {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    pub buf: Box<[u8]>,
    #[offset(40)]
    pub guard: u8,
}
impl Slot_std_vector_bool__std_allocator_bool___ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<CxxVector<bool>> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, buf).reinterpret_cast::<CxxVector<bool>>());
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({ Slot_std_vector_bool__std_allocator_bool___::get(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<CxxVector<bool>> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p =
                ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<CxxVector<bool>>();
            CxxVector::construct(__p.clone(), ());
            __p
        });
    }
}
impl Default for Slot_std_vector_bool__std_allocator_bool___ {
    fn default() -> Self {
        {
            Slot_std_vector_bool__std_allocator_bool___ {
                buf: (0..40).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Slot_std_function_void_____ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub buf: Box<[u8]>,
    #[offset(8)]
    pub guard: u8,
}
impl Slot_std_function_void_____ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_function_void____>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_function_void____ as Destructible>::destroy(LvalueRef::bind(
                ({ Slot_std_function_void_____::get(LvalueRef::bind(this.clone())) }).as_pointer(),
            ))
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_function_void____> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_function_void____>();
            (__p.clone()).write(<std_function_void____>::default());
            __p
        });
    }
}
impl Default for Slot_std_function_void_____ {
    fn default() -> Self {
        {
            Slot_std_function_void_____ {
                buf: (0..8).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Slot_std_shared_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub buf: Box<[u8]>,
    #[offset(16)]
    pub guard: u8,
}
impl Slot_std_shared_ptr_int__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_shared_ptr_int_>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_shared_ptr_int_ as Destructible>::destroy(LvalueRef::bind(
                ({ Slot_std_shared_ptr_int__::get(LvalueRef::bind(this.clone())) }).as_pointer(),
            ))
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_shared_ptr_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p =
                ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<std_shared_ptr_int_>();
            (__p.clone()).write(<std_shared_ptr_int_>::default());
            __p
        });
    }
}
impl Default for Slot_std_shared_ptr_int__ {
    fn default() -> Self {
        {
            Slot_std_shared_ptr_int__ {
                buf: (0..16).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Slot_std_weak_ptr_int__ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub buf: Box<[u8]>,
    #[offset(16)]
    pub guard: u8,
}
impl Slot_std_weak_ptr_int__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_weak_ptr_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_weak_ptr_int_>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_weak_ptr_int_ as Destructible>::destroy(LvalueRef::bind(
                ({ Slot_std_weak_ptr_int__::get(LvalueRef::bind(this.clone())) }).as_pointer(),
            ))
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_weak_ptr_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p =
                ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<std_weak_ptr_int_>();
            (__p.clone()).write(<std_weak_ptr_int_>::default());
            __p
        });
    }
}
impl Default for Slot_std_weak_ptr_int__ {
    fn default() -> Self {
        {
            Slot_std_weak_ptr_int__ {
                buf: (0..16).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Slot_std_unique_ptr_int__std_default_delete_int___ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub buf: Box<[u8]>,
    #[offset(8)]
    pub guard: u8,
}
impl Slot_std_unique_ptr_int__std_default_delete_int___ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf)
                .reinterpret_cast::<std_unique_ptr_int__std_default_delete_int__>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(
                LvalueRef::bind(
                    ({
                        Slot_std_unique_ptr_int__std_default_delete_int___::get(LvalueRef::bind(
                            this.clone(),
                        ))
                    })
                    .as_pointer(),
                ),
            )
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_unique_ptr_int__std_default_delete_int__>();
            std_unique_ptr_int__std_default_delete_int__::construct(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_unique_ptr_int__std_default_delete_int___ {
    fn default() -> Self {
        {
            Slot_std_unique_ptr_int__std_default_delete_int___ {
                buf: (0..8).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    pub buf: Box<[u8]>,
    #[offset(24)]
    pub guard: u8,
}
impl Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ {
    pub fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> {
        let this = this.as_pointer();
        return LvalueRef ::bind ( array_field_ptr!(this , buf) .reinterpret_cast::<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___>() ) ;
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue((  { Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() )) ;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this , buf) ).to_any() ).reinterpret_cast::<std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___ >();
            std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(__p.clone()) ;
            __p
        });
    }
}
impl Default for Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ {
    fn default() -> Self {
        {
            Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ {
                buf: (0..24).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct Slot_std_set_int__std_less_int___std_allocator_int___ {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    pub buf: Box<[u8]>,
    #[offset(24)]
    pub guard: u8,
}
impl Slot_std_set_int__std_less_int___std_allocator_int___ {
    pub fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_set_int__std_less_int___std_allocator_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf)
                .reinterpret_cast::<std_set_int__std_less_int___std_allocator_int__>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({
                Slot_std_set_int__std_less_int___std_allocator_int___::get(LvalueRef::bind(
                    this.clone(),
                ))
            })
            .as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_set_int__std_less_int___std_allocator_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_set_int__std_less_int___std_allocator_int__>();
            std_set_int__std_less_int___std_allocator_int__::constructor_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_set_int__std_less_int___std_allocator_int___ {
    fn default() -> Self {
        {
            Slot_std_set_int__std_less_int___std_allocator_int___ {
                buf: (0..24).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(64)]
pub struct Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____
{
    #[offset(0)]
    #[byte_size(56)]
    #[array_len(56)]
    pub buf: Box<[u8]>,
    #[offset(56)]
    pub guard: u8,
}
impl Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ { pub fn get ( this: LvalueRef<Self> , ) -> LvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); return LvalueRef ::bind ( array_field_ptr!(this , buf) .reinterpret_cast::<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___>() ) ;
} pub fn end ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); Destructible::destroy(ReferenceBinding::bind_lvalue((  { Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____::get ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn make_1 ( this: LvalueRef<Self> , ) -> LvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); return LvalueRef ::bind ( { let __p = ((array_field_ptr!(this , buf) ).to_any() ).reinterpret_cast::<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >(); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1(__p.clone()) ;
__p } ) ;
} }
impl Default for Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ { fn default() -> Self { { Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ { buf : (0..56).map(|_| 0_u8).collect::<Box<[u8 ]>>() , guard : 90_u8 , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Slot_std_optional_int__ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub buf: Box<[u8]>,
    #[offset(8)]
    pub guard: u8,
}
impl Slot_std_optional_int__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_optional_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_optional_int_>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({ Slot_std_optional_int__::get(LvalueRef::bind(this.clone())) }).as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_optional_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p =
                ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<std_optional_int_>();
            std_optional_int_::constructor_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_optional_int__ {
    fn default() -> Self {
        {
            Slot_std_optional_int__ {
                buf: (0..8).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct Slot_std_optional_std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    pub buf: Box<[u8]>,
    #[offset(40)]
    pub guard: u8,
}
impl Slot_std_optional_std_basic_string_char___ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_optional_std_basic_string_char__>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({ Slot_std_optional_std_basic_string_char___::get(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_optional_std_basic_string_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_optional_std_basic_string_char__>();
            std_optional_std_basic_string_char__::constructor_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_optional_std_basic_string_char___ {
    fn default() -> Self {
        {
            Slot_std_optional_std_basic_string_char___ {
                buf: (0..40).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Slot_std_optional_double__ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub buf: Box<[u8]>,
    #[offset(16)]
    pub guard: u8,
}
impl Slot_std_optional_double__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_optional_double_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_optional_double_>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({ Slot_std_optional_double__::get(LvalueRef::bind(this.clone())) }).as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_optional_double_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p =
                ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<std_optional_double_>();
            std_optional_double_::constructor_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_optional_double__ {
    fn default() -> Self {
        {
            Slot_std_optional_double__ {
                buf: (0..16).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(3)]
pub struct Slot_std_optional_char__ {
    #[offset(0)]
    #[byte_size(2)]
    #[array_len(2)]
    pub buf: Box<[u8]>,
    #[offset(2)]
    pub guard: u8,
}
impl Slot_std_optional_char__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_optional_char_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_optional_char_>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({ Slot_std_optional_char__::get(LvalueRef::bind(this.clone())) }).as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_optional_char_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p =
                ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<std_optional_char_>();
            std_optional_char_::constructor_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_optional_char__ {
    fn default() -> Self {
        {
            Slot_std_optional_char__ {
                buf: (0..2).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct Slot_std_variant_int__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    pub buf: Box<[u8]>,
    #[offset(40)]
    pub guard: u8,
}
impl Slot_std_variant_int__std_basic_string_char___ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf)
                .reinterpret_cast::<std_variant_int__std_basic_string_char__>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({
                Slot_std_variant_int__std_basic_string_char___::get(LvalueRef::bind(this.clone()))
            })
            .as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_variant_int__std_basic_string_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_variant_int__std_basic_string_char__>();
            std_variant_int__std_basic_string_char__::construct(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_variant_int__std_basic_string_char___ {
    fn default() -> Self {
        {
            Slot_std_variant_int__std_basic_string_char___ {
                buf: (0..40).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(6)]
pub struct Slot_std_variant_char__short__ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    pub buf: Box<[u8]>,
    #[offset(4)]
    pub guard: u8,
}
impl Slot_std_variant_char__short__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_variant_char__short_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_variant_char__short_>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({ Slot_std_variant_char__short__::get(LvalueRef::bind(this.clone())) }).as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_variant_char__short_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_variant_char__short_>();
            std_variant_char__short_::construct_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_variant_char__short__ {
    fn default() -> Self {
        {
            Slot_std_variant_char__short__ {
                buf: (0..4).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Slot_std_pair_char__int__ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub buf: Box<[u8]>,
    #[offset(8)]
    pub guard: u8,
}
impl Slot_std_pair_char__int__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<(Value<i8>, Value<i32>)> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<(Value<i8>, Value<i32>)>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({ Slot_std_pair_char__int__::get(LvalueRef::bind(this.clone())) }).as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<(Value<i8>, Value<i32>)> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<(Value<i8>, Value<i32>)>();
            (__p.clone()).write((Rc::new(RefCell::new(0_i8)), Rc::new(RefCell::new(0_i32))));
            __p
        });
    }
}
impl Default for Slot_std_pair_char__int__ {
    fn default() -> Self {
        {
            Slot_std_pair_char__int__ {
                buf: (0..8).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct Slot_std_pair_int__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    pub buf: Box<[u8]>,
    #[offset(40)]
    pub guard: u8,
}
impl Slot_std_pair_int__std_basic_string_char___ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<(Value<i32>, Value<Vec<i8>>)> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({ Slot_std_pair_int__std_basic_string_char___::get(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<(Value<i32>, Value<Vec<i8>>)> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>();
            (__p.clone()).write((Rc::new(RefCell::new(0_i32)), Rc::new(RefCell::new(vec![0]))));
            __p
        });
    }
}
impl Default for Slot_std_pair_int__std_basic_string_char___ {
    fn default() -> Self {
        {
            Slot_std_pair_int__std_basic_string_char___ {
                buf: (0..40).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Slot_std_tuple_char__int__char__ {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(12)]
    pub buf: Box<[u8]>,
    #[offset(12)]
    pub guard: u8,
}
impl Slot_std_tuple_char__int__char__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_tuple_char__int__char_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_tuple_char__int__char_>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({ Slot_std_tuple_char__int__char__::get(LvalueRef::bind(this.clone())) }).as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_tuple_char__int__char_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_tuple_char__int__char_>();
            std_tuple_char__int__char_::construct(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_tuple_char__int__char__ {
    fn default() -> Self {
        {
            Slot_std_tuple_char__int__char__ {
                buf: (0..12).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct Slot_std_tuple_std_basic_string_char___int__ {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    pub buf: Box<[u8]>,
    #[offset(40)]
    pub guard: u8,
}
impl Slot_std_tuple_std_basic_string_char___int__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_tuple_std_basic_string_char___int_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf)
                .reinterpret_cast::<std_tuple_std_basic_string_char___int_>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({ Slot_std_tuple_std_basic_string_char___int__::get(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_tuple_std_basic_string_char___int_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_tuple_std_basic_string_char___int_>();
            std_tuple_std_basic_string_char___int_::construct(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_tuple_std_basic_string_char___int__ {
    fn default() -> Self {
        {
            Slot_std_tuple_std_basic_string_char___int__ {
                buf: (0..40).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct Slot_std_deque_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    pub buf: Box<[u8]>,
    #[offset(40)]
    pub guard: u8,
}
impl Slot_std_deque_int__std_allocator_int___ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_deque_int__std_allocator_int__>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_deque_int__std_allocator_int__ as Destructible>::destroy(LvalueRef::bind(
                ({ Slot_std_deque_int__std_allocator_int___::get(LvalueRef::bind(this.clone())) })
                    .as_pointer(),
            ))
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_deque_int__std_allocator_int__>();
            std_deque_int__std_allocator_int__::constructor_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_deque_int__std_allocator_int___ {
    fn default() -> Self {
        {
            Slot_std_deque_int__std_allocator_int___ {
                buf: (0..40).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct Slot_std_list_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(24)]
    #[array_len(24)]
    pub buf: Box<[u8]>,
    #[offset(24)]
    pub guard: u8,
}
impl Slot_std_list_int__std_allocator_int___ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_list_int__std_allocator_int__>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_list_int__std_allocator_int__ as Destructible>::destroy(LvalueRef::bind(
                ({ Slot_std_list_int__std_allocator_int___::get(LvalueRef::bind(this.clone())) })
                    .as_pointer(),
            ))
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_list_int__std_allocator_int__>();
            std_list_int__std_allocator_int__::constructor_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_list_int__std_allocator_int___ {
    fn default() -> Self {
        {
            Slot_std_list_int__std_allocator_int___ {
                buf: (0..24).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Slot_std_any_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub buf: Box<[u8]>,
    #[offset(8)]
    pub guard: u8,
}
impl Slot_std_any_ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, buf).reinterpret_cast::<std_any>());
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_any as Destructible>::destroy(LvalueRef::bind(
                ({ Slot_std_any_::get(LvalueRef::bind(this.clone())) }).as_pointer(),
            ))
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_any> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<std_any>();
            (__p.clone()).write(<std_any>::default());
            __p
        });
    }
}
impl Default for Slot_std_any_ {
    fn default() -> Self {
        {
            Slot_std_any_ {
                buf: (0..8).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Slot_std_basic_string_view_char__std_char_traits_char___ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub buf: Box<[u8]>,
    #[offset(16)]
    pub guard: u8,
}
impl Slot_std_basic_string_view_char__std_char_traits_char___ {
    pub fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_string_view_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf)
                .reinterpret_cast::<std_basic_string_view_char__std_char_traits_char__>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({
            Slot_std_basic_string_view_char__std_char_traits_char___::get(LvalueRef::bind(
                this.clone(),
            ))
        })
        .as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_string_view_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_basic_string_view_char__std_char_traits_char__>();
            (__p.clone()).write(<std_basic_string_view_char__std_char_traits_char__>::default());
            __p
        });
    }
}
impl Default for Slot_std_basic_string_view_char__std_char_traits_char___ {
    fn default() -> Self {
        {
            Slot_std_basic_string_view_char__std_char_traits_char___ {
                buf: (0..16).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Slot_std_complex_float__ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub buf: Box<[u8]>,
    #[offset(8)]
    pub guard: u8,
}
impl Slot_std_complex_float__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_complex_float_> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf).reinterpret_cast::<std_complex_float_>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({ Slot_std_complex_float__::get(LvalueRef::bind(this.clone())) }).as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_complex_float_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_46: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_47: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __p = ((array_field_ptr!(this, buf)).to_any())
                    .reinterpret_cast::<std_complex_float_>();
                std_complex_float_::constructor_1(
                    __p.clone(),
                    LvalueRef::bind(temporary!(__tmp_46 = Rc::new(RefCell::new(0_f32)))),
                    LvalueRef::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(0_f32)))),
                );
                __p
            }
        });
    }
}
impl Default for Slot_std_complex_float__ {
    fn default() -> Self {
        {
            Slot_std_complex_float__ {
                buf: (0..8).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct Slot_std_mutex_ {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    pub buf: Box<[u8]>,
    #[offset(40)]
    pub guard: u8,
}
impl Slot_std_mutex_ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_mutex> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, buf).reinterpret_cast::<std_mutex>());
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_mutex as Destructible>::destroy(LvalueRef::bind(
                ({ Slot_std_mutex_::get(LvalueRef::bind(this.clone())) }).as_pointer(),
            ))
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_mutex> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<std_mutex>();
            std_mutex::constructor_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_mutex_ {
    fn default() -> Self {
        {
            Slot_std_mutex_ {
                buf: (0..40).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Slot_std_thread_ {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    pub buf: Box<[u8]>,
    #[offset(8)]
    pub guard: u8,
}
impl Slot_std_thread_ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_thread> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, buf).reinterpret_cast::<std_thread>());
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_thread as Destructible>::destroy(LvalueRef::bind(
                ({ Slot_std_thread_::get(LvalueRef::bind(this.clone())) }).as_pointer(),
            ))
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_thread> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<std_thread>();
            (__p.clone()).write(<std_thread>::default());
            __p
        });
    }
}
impl Default for Slot_std_thread_ {
    fn default() -> Self {
        {
            Slot_std_thread_ {
                buf: (0..8).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Slot_std_future_int__ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub buf: Box<[u8]>,
    #[offset(16)]
    pub guard: u8,
}
impl Slot_std_future_int__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_future_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, buf).reinterpret_cast::<std_future_int_>());
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({ Slot_std_future_int__::get(LvalueRef::bind(this.clone())) }).as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_future_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p =
                ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<std_future_int_>();
            (__p.clone()).write(<std_future_int_>::default());
            __p
        });
    }
}
impl Default for Slot_std_future_int__ {
    fn default() -> Self {
        {
            Slot_std_future_int__ {
                buf: (0..16).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Slot_std_promise_int__ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub buf: Box<[u8]>,
    #[offset(16)]
    pub guard: u8,
}
impl Slot_std_promise_int__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<std_promise_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, buf).reinterpret_cast::<std_promise_int_>());
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({ Slot_std_promise_int__::get(LvalueRef::bind(this.clone())) }).as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<std_promise_int_> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p =
                ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<std_promise_int_>();
            std_promise_int_::constructor_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_promise_int__ {
    fn default() -> Self {
        {
            Slot_std_promise_int__ {
                buf: (0..16).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct Slot_std_optional_std_vector_int__std_allocator_int____ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    pub buf: Box<[u8]>,
    #[offset(32)]
    pub guard: u8,
}
impl Slot_std_optional_std_vector_int__std_allocator_int____ {
    pub fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_optional_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf)
                .reinterpret_cast::<std_optional_std_vector_int__std_allocator_int___>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            ({
                Slot_std_optional_std_vector_int__std_allocator_int____::get(LvalueRef::bind(
                    this.clone(),
                ))
            })
            .as_pointer(),
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_optional_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_optional_std_vector_int__std_allocator_int___>();
            std_optional_std_vector_int__std_allocator_int___::constructor_1(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_optional_std_vector_int__std_allocator_int____ {
    fn default() -> Self {
        {
            Slot_std_optional_std_vector_int__std_allocator_int____ {
                buf: (0..32).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Slot_Small_ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub buf: Box<[u8]>,
    #[offset(16)]
    pub guard: u8,
}
impl Slot_Small_ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<Small> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, buf).reinterpret_cast::<Small>());
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({ Slot_Small_::get(LvalueRef::bind(this.clone())) }).as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<Small> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any()).reinterpret_cast::<Small>();
            (__p.clone()).write(<Small>::default());
            __p
        });
    }
}
impl Default for Slot_Small_ {
    fn default() -> Self {
        {
            Slot_Small_ {
                buf: (0..16).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Slot_std_array_char__3__ {
    #[offset(0)]
    #[byte_size(3)]
    #[array_len(3)]
    pub buf: Box<[u8]>,
    #[offset(3)]
    pub guard: u8,
}
impl Slot_std_array_char__3__ {
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<Box<[i8]>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf)
                .reinterpret_cast::<i8>()
                .to_array(3),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = ({ Slot_std_array_char__3__::get(LvalueRef::bind(this.clone())) }).as_pointer();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(this: LvalueRef<Self>) -> LvalueRef<Box<[i8]>> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<i8>()
                .to_array(3);
            (__p.clone()).write((0..3).map(|_| 0_i8).collect());
            __p
        });
    }
}
impl Default for Slot_std_array_char__3__ {
    fn default() -> Self {
        {
            Slot_std_array_char__3__ {
                buf: (0..3).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct Slot_std_unique_ptr_int__std_function_void__int_ptr____ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    pub buf: Box<[u8]>,
    #[offset(16)]
    pub guard: u8,
}
impl Slot_std_unique_ptr_int__std_function_void__int_ptr____ {
    pub fn get(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_function_void__int_ptr___> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            array_field_ptr!(this, buf)
                .reinterpret_cast::<std_unique_ptr_int__std_function_void__int_ptr___>(),
        );
    }
    pub fn end(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <std_unique_ptr_int__std_function_void__int_ptr___ as Destructible>::destroy(
                LvalueRef::bind(
                    ({
                        Slot_std_unique_ptr_int__std_function_void__int_ptr____::get(
                            LvalueRef::bind(this.clone()),
                        )
                    })
                    .as_pointer(),
                ),
            )
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn make_1(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_unique_ptr_int__std_function_void__int_ptr___> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            let __p = ((array_field_ptr!(this, buf)).to_any())
                .reinterpret_cast::<std_unique_ptr_int__std_function_void__int_ptr___>();
            std_unique_ptr_int__std_function_void__int_ptr___::construct(__p.clone());
            __p
        });
    }
}
impl Default for Slot_std_unique_ptr_int__std_function_void__int_ptr____ {
    fn default() -> Self {
        {
            Slot_std_unique_ptr_int__std_function_void__int_ptr____ {
                buf: (0..16).map(|_| 0_u8).collect::<Box<[u8]>>(),
                guard: 90_u8,
            }
        }
    }
}
pub fn check_182(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_basic_string_char__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_basic_string_char__>::default())
            .collect::<Box<[Slot_std_basic_string_char__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_basic_string_char__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_basic_string_char__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_184(mut name: Ptr<i8>) {
    let s : Value<Box<[ Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ]> > = Rc::new(RefCell::new((0..2).map(|_| <Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default()).collect::<Box<[Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ]>>() )) ;
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::make_1(
            LvalueRef::bind(s.decay().offset(0)),
        )
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___::end(
            LvalueRef::bind(s.decay().offset(0)),
        )
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_186(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_vector_int__std_allocator_int___]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_vector_int__std_allocator_int___>::default())
            .collect::<Box<[Slot_std_vector_int__std_allocator_int___]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_vector_int__std_allocator_int___::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_vector_int__std_allocator_int___::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_188(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_vector_bool__std_allocator_bool___]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_vector_bool__std_allocator_bool___>::default())
            .collect::<Box<[Slot_std_vector_bool__std_allocator_bool___]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_vector_bool__std_allocator_bool___::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_vector_bool__std_allocator_bool___::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_190(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_function_void_____]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_function_void_____>::default())
            .collect::<Box<[Slot_std_function_void_____]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_function_void_____::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_function_void_____::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_192(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_shared_ptr_int__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_shared_ptr_int__>::default())
            .collect::<Box<[Slot_std_shared_ptr_int__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_shared_ptr_int__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_shared_ptr_int__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_194(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_weak_ptr_int__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_weak_ptr_int__>::default())
            .collect::<Box<[Slot_std_weak_ptr_int__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_weak_ptr_int__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_weak_ptr_int__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_196(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_unique_ptr_int__std_default_delete_int___]>> =
        Rc::new(RefCell::new(
            (0..2)
                .map(|_| <Slot_std_unique_ptr_int__std_default_delete_int___>::default())
                .collect::<Box<[Slot_std_unique_ptr_int__std_default_delete_int___]>>(),
        ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_unique_ptr_int__std_default_delete_int___::make_1(LvalueRef::bind(
            s.decay().offset(0),
        ))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_unique_ptr_int__std_default_delete_int___::end(LvalueRef::bind(
            s.decay().offset(0),
        ))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_198(mut name: Ptr<i8>) {
    let s : Value<Box<[ Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ ]> > = Rc::new(RefCell::new((0..2).map(|_| <Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ >::default()).collect::<Box<[Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____ ]>>() )) ;
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::make_1(
            LvalueRef::bind(s.decay().offset(0)),
        )
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int____::end(
            LvalueRef::bind(s.decay().offset(0)),
        )
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_200(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_set_int__std_less_int___std_allocator_int___]>> =
        Rc::new(RefCell::new(
            (0..2)
                .map(|_| <Slot_std_set_int__std_less_int___std_allocator_int___>::default())
                .collect::<Box<[Slot_std_set_int__std_less_int___std_allocator_int___]>>(),
        ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_set_int__std_less_int___std_allocator_int___::make_1(LvalueRef::bind(
            s.decay().offset(0),
        ))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_set_int__std_less_int___std_allocator_int___::end(LvalueRef::bind(
            s.decay().offset(0),
        ))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_202(mut name: Ptr<i8>) {
    let s : Value<Box<[ Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ ]> > = Rc::new(RefCell::new((0..2).map(|_| <Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ >::default()).collect::<Box<[Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____ ]>>() )) ;
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____::make_1 ( LvalueRef::bind(s .decay() .offset(0 ) ) , )
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____::end ( LvalueRef::bind(s .decay() .offset(0 ) ) , )
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_204(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_optional_int__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_optional_int__>::default())
            .collect::<Box<[Slot_std_optional_int__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_optional_int__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_optional_int__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_206(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_optional_std_basic_string_char___]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_optional_std_basic_string_char___>::default())
            .collect::<Box<[Slot_std_optional_std_basic_string_char___]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_optional_std_basic_string_char___::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_optional_std_basic_string_char___::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_208(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_optional_double__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_optional_double__>::default())
            .collect::<Box<[Slot_std_optional_double__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_optional_double__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_optional_double__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_210(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_optional_char__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_optional_char__>::default())
            .collect::<Box<[Slot_std_optional_char__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_optional_char__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_optional_char__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_212(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_variant_int__std_basic_string_char___]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_variant_int__std_basic_string_char___>::default())
            .collect::<Box<[Slot_std_variant_int__std_basic_string_char___]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_variant_int__std_basic_string_char___::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_variant_int__std_basic_string_char___::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_214(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_variant_char__short__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_variant_char__short__>::default())
            .collect::<Box<[Slot_std_variant_char__short__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_variant_char__short__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_variant_char__short__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_216(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_pair_char__int__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_pair_char__int__>::default())
            .collect::<Box<[Slot_std_pair_char__int__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_pair_char__int__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_pair_char__int__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_218(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_pair_int__std_basic_string_char___]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_pair_int__std_basic_string_char___>::default())
            .collect::<Box<[Slot_std_pair_int__std_basic_string_char___]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_pair_int__std_basic_string_char___::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_pair_int__std_basic_string_char___::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_220(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_tuple_char__int__char__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_tuple_char__int__char__>::default())
            .collect::<Box<[Slot_std_tuple_char__int__char__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_tuple_char__int__char__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_tuple_char__int__char__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_222(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_tuple_std_basic_string_char___int__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_tuple_std_basic_string_char___int__>::default())
            .collect::<Box<[Slot_std_tuple_std_basic_string_char___int__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_tuple_std_basic_string_char___int__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_tuple_std_basic_string_char___int__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_224(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_deque_int__std_allocator_int___]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_deque_int__std_allocator_int___>::default())
            .collect::<Box<[Slot_std_deque_int__std_allocator_int___]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_deque_int__std_allocator_int___::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_deque_int__std_allocator_int___::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_226(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_list_int__std_allocator_int___]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_list_int__std_allocator_int___>::default())
            .collect::<Box<[Slot_std_list_int__std_allocator_int___]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_list_int__std_allocator_int___::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_list_int__std_allocator_int___::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_228(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_any_]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_any_>::default())
            .collect::<Box<[Slot_std_any_]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_any_::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_any_::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_230(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_basic_string_view_char__std_char_traits_char___]>> =
        Rc::new(RefCell::new(
            (0..2)
                .map(|_| <Slot_std_basic_string_view_char__std_char_traits_char___>::default())
                .collect::<Box<[Slot_std_basic_string_view_char__std_char_traits_char___]>>(),
        ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_basic_string_view_char__std_char_traits_char___::make_1(LvalueRef::bind(
            s.decay().offset(0),
        ))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_basic_string_view_char__std_char_traits_char___::end(LvalueRef::bind(
            s.decay().offset(0),
        ))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_232(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_complex_float__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_complex_float__>::default())
            .collect::<Box<[Slot_std_complex_float__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_complex_float__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_complex_float__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_234(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_mutex_]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_mutex_>::default())
            .collect::<Box<[Slot_std_mutex_]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_mutex_::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_mutex_::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_236(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_thread_]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_thread_>::default())
            .collect::<Box<[Slot_std_thread_]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_thread_::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_thread_::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_238(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_future_int__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_future_int__>::default())
            .collect::<Box<[Slot_std_future_int__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_future_int__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_future_int__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_240(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_promise_int__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_promise_int__>::default())
            .collect::<Box<[Slot_std_promise_int__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_promise_int__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_promise_int__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_242(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_optional_std_vector_int__std_allocator_int____]>> =
        Rc::new(RefCell::new(
            (0..2)
                .map(|_| <Slot_std_optional_std_vector_int__std_allocator_int____>::default())
                .collect::<Box<[Slot_std_optional_std_vector_int__std_allocator_int____]>>(),
        ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_optional_std_vector_int__std_allocator_int____::make_1(LvalueRef::bind(
            s.decay().offset(0),
        ))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_optional_std_vector_int__std_allocator_int____::end(LvalueRef::bind(
            s.decay().offset(0),
        ))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_244(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_Small_]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_Small_>::default())
            .collect::<Box<[Slot_Small_]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_Small_::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_Small_::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_246(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_array_char__3__]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| <Slot_std_array_char__3__>::default())
            .collect::<Box<[Slot_std_array_char__3__]>>(),
    ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_array_char__3__::make_1(LvalueRef::bind(s.decay().offset(0)))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_array_char__3__::end(LvalueRef::bind(s.decay().offset(0)))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
pub fn check_248(mut name: Ptr<i8>) {
    let s: Value<Box<[Slot_std_unique_ptr_int__std_function_void__int_ptr____]>> =
        Rc::new(RefCell::new(
            (0..2)
                .map(|_| <Slot_std_unique_ptr_int__std_function_void__int_ptr____>::default())
                .collect::<Box<[Slot_std_unique_ptr_int__std_function_void__int_ptr____]>>(),
        ));
    array_elem!(s.decay().offset(1), buf, 0).write(7_u8);
    {
        Slot_std_unique_ptr_int__std_function_void__int_ptr____::make_1(LvalueRef::bind(
            s.decay().offset(0),
        ))
    };
    let mut ok: i32 = ((({ (*s.borrow())[(0) as usize].guard } as i32) == 90)
        && (((array_elem!(s.decay().offset(1), buf, 0).read()) as i32) == 7))
        as i32;
    {
        Slot_std_unique_ptr_int__std_function_void__int_ptr____::end(LvalueRef::bind(
            s.decay().offset(0),
        ))
    };
    printf!(b"%s %d\n", (name).clone(), ok);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct W_183 {
    #[offset(0)]
    #[byte_size(32)]
    pub v: Vec<i8>,
}
impl W_183 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_183>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write(field!(_a0, v).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(vec![0]);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct W_185 {
    #[offset(0)]
    #[byte_size(32)]
    pub v: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
}
impl W_185 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_185>>) {
        let _a0 = _a0.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_185>) {
        let _a0 = _a0.as_pointer();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            field_ptr!(this, v),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct W_187 {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl W_187 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_187>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, v), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct W_189 {
    #[offset(0)]
    #[byte_size(40)]
    pub v: CxxVector<bool>,
}
impl W_189 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_189>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, v), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct W_191 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: std_function_void____,
}
impl W_191 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_191>>) {
        let _a0 = _a0.const_cast();
        std_function_void____::constructor_3(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_191>) {
        let _a0 = _a0.as_pointer();
        std_function_void____::constructor_4(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_191 {
    fn default() -> Self {
        {
            W_191 {
                v: <std_function_void____>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct W_193 {
    #[offset(0)]
    #[byte_size(16)]
    pub v: std_shared_ptr_int_,
}
impl W_193 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_193>>) {
        let _a0 = _a0.const_cast();
        std_shared_ptr_int_::constructor_9(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_193>) {
        let _a0 = _a0.as_pointer();
        std_shared_ptr_int_::constructor_11(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_193 {
    fn default() -> Self {
        {
            W_193 {
                v: <std_shared_ptr_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct W_195 {
    #[offset(0)]
    #[byte_size(16)]
    pub v: std_weak_ptr_int_,
}
impl W_195 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_195>>) {
        let _a0 = _a0.const_cast();
        std_weak_ptr_int_::constructor_2(field_ptr!(this, v), LvalueRef::bind(field_ptr!(_a0, v)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_195>) {
        let _a0 = _a0.as_pointer();
        std_weak_ptr_int_::constructor_5(field_ptr!(this, v), RvalueRef::bind(field_ptr!(_a0, v)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_195 {
    fn default() -> Self {
        {
            W_195 {
                v: <std_weak_ptr_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct W_197 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: std_unique_ptr_int__std_default_delete_int__,
}
impl W_197 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_197>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_int__std_default_delete_int__::construct(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct W_199 {
    #[offset(0)]
    #[byte_size(24)]
    pub v: std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___,
}
impl W_199 {
    pub fn constructor_1(this: Ptr<Self>) {
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_1(
            field_ptr!(this, v),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_199>>) {
        let _a0 = _a0.const_cast();
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_3(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_199>) {
        let _a0 = _a0.as_pointer();
        std_map_int__int__std_less_int___std_allocator_std_pair_const_int__int___::constructor_4(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct W_201 {
    #[offset(0)]
    #[byte_size(24)]
    pub v: std_set_int__std_less_int___std_allocator_int__,
}
impl W_201 {
    pub fn constructor_1(this: Ptr<Self>) {
        std_set_int__std_less_int___std_allocator_int__::constructor_1(field_ptr!(this, v));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_201>>) {
        let _a0 = _a0.const_cast();
        std_set_int__std_less_int___std_allocator_int__::constructor_3(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_201>) {
        let _a0 = _a0.as_pointer();
        std_set_int__std_less_int___std_allocator_int__::constructor_4(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct W_203 { #[offset(0)] #[byte_size(56)] pub v : std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ , }
impl W_203 {
    pub fn constructor_1(this: Ptr<Self>) {
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1(field_ptr!(this, v)) ;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_203>>) {
        let _a0 = _a0.const_cast();
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_3(field_ptr!(this, v), LvalueRef::bind(field_ptr!(_a0 , v) )) ;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_203>) {
        let _a0 = _a0.as_pointer();
        std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_4(field_ptr!(this, v), RvalueRef::bind(field_ptr!(_a0 , v) )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct W_205 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: std_optional_int_,
}
impl W_205 {
    pub fn constructor_1(this: Ptr<Self>) {
        std_optional_int_::constructor_1(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct W_207 {
    #[offset(0)]
    #[byte_size(40)]
    pub v: std_optional_std_basic_string_char__,
}
impl W_207 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_207>>) {
        let _a0 = _a0.const_cast();
        std_optional_std_basic_string_char__::constructor_4(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_207>) {
        let _a0 = _a0.as_pointer();
        std_optional_std_basic_string_char__::constructor_5(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_optional_std_basic_string_char__::constructor_1(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct W_209 {
    #[offset(0)]
    #[byte_size(16)]
    pub v: std_optional_double_,
}
impl W_209 {
    pub fn constructor_1(this: Ptr<Self>) {
        std_optional_double_::constructor_1(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2)]
pub struct W_211 {
    #[offset(0)]
    #[byte_size(2)]
    pub v: std_optional_char_,
}
impl W_211 {
    pub fn constructor_1(this: Ptr<Self>) {
        std_optional_char_::constructor_1(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct W_213 {
    #[offset(0)]
    #[byte_size(40)]
    pub v: std_variant_int__std_basic_string_char__,
}
impl W_213 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_213>>) {
        let _a0 = _a0.const_cast();
        std_variant_int__std_basic_string_char__::constructor_2(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_213>) {
        let _a0 = _a0.as_pointer();
        std_variant_int__std_basic_string_char__::constructor_3(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_variant_int__std_basic_string_char__::construct(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct W_215 {
    #[offset(0)]
    #[byte_size(4)]
    pub v: std_variant_char__short_,
}
impl W_215 {
    pub fn constructor_1(this: Ptr<Self>) {
        std_variant_char__short_::construct_1(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise, CopyAssignable,
)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct W_217 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: (Value<i8>, Value<i32>),
}
impl W_217 {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write((Rc::new(RefCell::new(0_i8)), Rc::new(RefCell::new(0_i32))));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct W_219 {
    #[offset(0)]
    #[byte_size(40)]
    pub v: (Value<i32>, Value<Vec<i8>>),
}
impl W_219 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_219>) {
        let _a0 = _a0.as_pointer();
        Constructor::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write((Rc::new(RefCell::new(0_i32)), Rc::new(RefCell::new(vec![0]))));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(12)]
pub struct W_221 {
    #[offset(0)]
    #[byte_size(12)]
    pub v: std_tuple_char__int__char_,
}
impl W_221 {
    pub fn constructor_1(this: Ptr<Self>) {
        std_tuple_char__int__char_::construct(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct W_223 {
    #[offset(0)]
    #[byte_size(40)]
    pub v: std_tuple_std_basic_string_char___int_,
}
impl W_223 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_223>) {
        let _a0 = _a0.as_pointer();
        std_tuple_std_basic_string_char___int_::constructor_5(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_tuple_std_basic_string_char___int_::construct(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct W_225 {
    #[offset(0)]
    #[byte_size(40)]
    pub v: std_deque_int__std_allocator_int__,
}
impl W_225 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_225>>) {
        let _a0 = _a0.const_cast();
        std_deque_int__std_allocator_int__::constructor_7(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_225>) {
        let _a0 = _a0.as_pointer();
        std_deque_int__std_allocator_int__::constructor_9(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_deque_int__std_allocator_int__::constructor_1(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct W_227 {
    #[offset(0)]
    #[byte_size(24)]
    pub v: std_list_int__std_allocator_int__,
}
impl W_227 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_227>>) {
        let _a0 = _a0.const_cast();
        std_list_int__std_allocator_int__::constructor_7(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_227>) {
        let _a0 = _a0.as_pointer();
        std_list_int__std_allocator_int__::constructor_9(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_list_int__std_allocator_int__::constructor_1(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(8)]
pub struct W_229 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: std_any,
}
impl W_229 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_229>>) {
        let _a0 = _a0.const_cast();
        std_any::constructor_2(field_ptr!(this, v), LvalueRef::bind(field_ptr!(_a0, v)));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_229>) {
        let _a0 = _a0.as_pointer();
        std_any::constructor_3(field_ptr!(this, v), RvalueRef::bind(field_ptr!(_a0, v)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_229 {
    fn default() -> Self {
        {
            W_229 {
                v: <std_any>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct W_231 {
    #[offset(0)]
    #[byte_size(16)]
    pub v: std_basic_string_view_char__std_char_traits_char__,
}
impl W_231 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_231 {
    fn default() -> Self {
        {
            W_231 {
                v: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct W_233 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: std_complex_float_,
}
impl W_233 {
    pub fn constructor_1(this: Ptr<Self>) {
        {
            temporary!(__tmp_48: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_49: Value<f32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_complex_float_::constructor_1(
                field_ptr!(this, v),
                LvalueRef::bind(temporary!(__tmp_48 = Rc::new(RefCell::new(0_f32)))),
                LvalueRef::bind(temporary!(__tmp_49 = Rc::new(RefCell::new(0_f32)))),
            )
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(40)]
pub struct W_235 {
    #[offset(0)]
    #[byte_size(40)]
    pub v: std_mutex,
}
impl W_235 {
    pub fn constructor_1(this: Ptr<Self>) {
        std_mutex::constructor_1(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct W_237 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: std_thread,
}
impl W_237 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_237>) {
        let _a0 = _a0.as_pointer();
        std_thread::constructor_4(field_ptr!(this, v), RvalueRef::bind(field_ptr!(_a0, v)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_237 {
    fn default() -> Self {
        {
            W_237 {
                v: <std_thread>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct W_239 {
    #[offset(0)]
    #[byte_size(16)]
    pub v: std_future_int_,
}
impl W_239 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_239>) {
        let _a0 = _a0.as_pointer();
        std_future_int_::constructor_3(field_ptr!(this, v), RvalueRef::bind(field_ptr!(_a0, v)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W_239 {
    fn default() -> Self {
        {
            W_239 {
                v: <std_future_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct W_241 {
    #[offset(0)]
    #[byte_size(16)]
    pub v: std_promise_int_,
}
impl W_241 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_241>) {
        let _a0 = _a0.as_pointer();
        std_promise_int_::constructor_2(field_ptr!(this, v), RvalueRef::bind(field_ptr!(_a0, v)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_promise_int_::constructor_1(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct W_243 {
    #[offset(0)]
    #[byte_size(32)]
    pub v: std_optional_std_vector_int__std_allocator_int___,
}
impl W_243 {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<W_243>>) {
        let _a0 = _a0.const_cast();
        std_optional_std_vector_int__std_allocator_int___::constructor_4(
            field_ptr!(this, v),
            LvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_243>) {
        let _a0 = _a0.as_pointer();
        std_optional_std_vector_int__std_allocator_int___::constructor_5(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_optional_std_vector_int__std_allocator_int___::constructor_1(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct W_245 {
    #[offset(0)]
    #[byte_size(16)]
    pub v: Small,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(3)]
pub struct W_247 {
    #[offset(0)]
    #[byte_size(3)]
    #[array_len(3)]
    pub v: Box<[i8]>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct W_249 {
    #[offset(0)]
    #[byte_size(16)]
    pub v: std_unique_ptr_int__std_function_void__int_ptr___,
}
impl W_249 {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W_249>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_int__std_function_void__int_ptr___::constructor_6(
            field_ptr!(this, v),
            RvalueRef::bind(field_ptr!(_a0, v)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_int__std_function_void__int_ptr___::construct(field_ptr!(this, v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Small {
    #[offset(0)]
    pub a: i8,
    #[offset(2)]
    pub b: i16,
    #[offset(4)]
    pub c: i32,
    #[offset(8)]
    pub d: f64,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        check_182(Ptr::<i8>::from_string_literal(b"std::string"))
    };
    {
        check_184(Ptr::<i8>::from_string_literal(b"std::wstring"))
    };
    {
        check_186(Ptr::<i8>::from_string_literal(b"std::vector<int>"))
    };
    {
        check_188(Ptr::<i8>::from_string_literal(b"std::vector<bool>"))
    };
    {
        check_190(Ptr::<i8>::from_string_literal(b"std::function<void()>"))
    };
    {
        check_192(Ptr::<i8>::from_string_literal(b"std::shared_ptr<int>"))
    };
    {
        check_194(Ptr::<i8>::from_string_literal(b"std::weak_ptr<int>"))
    };
    {
        check_196(Ptr::<i8>::from_string_literal(b"std::unique_ptr<int>"))
    };
    {
        check_198(Ptr::<i8>::from_string_literal(b"std::map<int, int>"))
    };
    {
        check_200(Ptr::<i8>::from_string_literal(b"std::set<int>"))
    };
    {
        check_202(Ptr::<i8>::from_string_literal(
            b"std::unordered_map<int, int>",
        ))
    };
    {
        check_204(Ptr::<i8>::from_string_literal(b"std::optional<int>"))
    };
    {
        check_206(Ptr::<i8>::from_string_literal(
            b"std::optional<std::string>",
        ))
    };
    {
        check_208(Ptr::<i8>::from_string_literal(b"std::optional<double>"))
    };
    {
        check_210(Ptr::<i8>::from_string_literal(b"std::optional<char>"))
    };
    {
        check_212(Ptr::<i8>::from_string_literal(
            b"std::variant<int, std::string>",
        ))
    };
    {
        check_214(Ptr::<i8>::from_string_literal(b"std::variant<char, short>"))
    };
    {
        check_216(Ptr::<i8>::from_string_literal(b"std::pair<char, int>"))
    };
    {
        check_218(Ptr::<i8>::from_string_literal(
            b"std::pair<int, std::string>",
        ))
    };
    {
        check_220(Ptr::<i8>::from_string_literal(
            b"std::tuple<char, int, char>",
        ))
    };
    {
        check_222(Ptr::<i8>::from_string_literal(
            b"std::tuple<std::string, int>",
        ))
    };
    {
        check_224(Ptr::<i8>::from_string_literal(b"std::deque<int>"))
    };
    {
        check_226(Ptr::<i8>::from_string_literal(b"std::list<int>"))
    };
    {
        check_228(Ptr::<i8>::from_string_literal(b"std::any"))
    };
    {
        check_230(Ptr::<i8>::from_string_literal(b"std::string_view"))
    };
    {
        check_232(Ptr::<i8>::from_string_literal(b"std::complex<float>"))
    };
    {
        check_234(Ptr::<i8>::from_string_literal(b"std::mutex"))
    };
    {
        check_236(Ptr::<i8>::from_string_literal(b"std::thread"))
    };
    {
        check_238(Ptr::<i8>::from_string_literal(b"std::future<int>"))
    };
    {
        check_240(Ptr::<i8>::from_string_literal(b"std::promise<int>"))
    };
    {
        check_242(Ptr::<i8>::from_string_literal(
            b"std::optional<std::vector<int>>",
        ))
    };
    {
        check_244(Ptr::<i8>::from_string_literal(b"Small"))
    };
    {
        check_246(Ptr::<i8>::from_string_literal(b"std::array<char, 3>"))
    };
    {
        check_248(Ptr::<i8>::from_string_literal(
            b"std::unique_ptr<int, std::function<void(int *)>>",
        ))
    };
    let cap: Value<FnPtr<fn() -> f64>> = Rc::new(RefCell::new(lambda!(
        {
            let x: Value<i32> = Rc::new(RefCell::new(1));
            let y: Value<f64> = Rc::new(RefCell::new(2_f64));
        },
        || -> f64 {
            return ((*x.borrow()) as f64) + (*y.borrow());
        }
    )));
    let sl: Value<Box<[Slot__lambda_at_sizes_of_library_objects_cpp_87_14__]>> =
        Rc::new(RefCell::new(
            (0..2)
                .map(|_| <Slot__lambda_at_sizes_of_library_objects_cpp_87_14__>::default())
                .collect::<Box<[Slot__lambda_at_sizes_of_library_objects_cpp_87_14__]>>(),
        ));
    {
        Slot__lambda_at_sizes_of_library_objects_cpp_87_14__::make_1_class__lambda_at_sizes_of_library_objects_cpp_87_14__ref ( LvalueRef::bind(sl .decay() .offset(0 ) ) , LvalueRef ::bind ( cap .as_pointer() ) , )
    };
    printf!(
        b"%g %d\n",
        {
            ({
                (*({
                    Slot__lambda_at_sizes_of_library_objects_cpp_87_14__::get(LvalueRef::bind(
                        sl.decay().offset(0),
                    ))
                })
                .as_pointer()
                .upgrade()
                .deref())
                .clone()
            })
            .call()
        },
        { (*sl.borrow())[(0) as usize].guard } as i32
    );
    {
        Slot__lambda_at_sizes_of_library_objects_cpp_87_14__::end(LvalueRef::bind(
            sl.decay().offset(0),
        ))
    };
    let k: Value<i32> = Rc::new(RefCell::new(3));
    let r: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let k: Ptr<i32> = k.as_pointer();
        },
        || -> i32 {
            return k.read();
        }
    )));
    let rl: Value<Slot__lambda_at_sizes_of_library_objects_cpp_93_12__> = Rc::new(RefCell::new(
        <Slot__lambda_at_sizes_of_library_objects_cpp_93_12__>::default(),
    ));
    {
        Slot__lambda_at_sizes_of_library_objects_cpp_93_12__::make_1_class__lambda_at_sizes_of_library_objects_cpp_93_12__ref ( LvalueRef::bind(rl .as_pointer() ) , LvalueRef ::bind ( r .as_pointer() ) , )
    };
    printf!(
        b"%d %d\n",
        {
            ({
                (*({
                    Slot__lambda_at_sizes_of_library_objects_cpp_93_12__::get(LvalueRef::bind(
                        rl.as_pointer(),
                    ))
                })
                .as_pointer()
                .upgrade()
                .deref())
                .clone()
            })
            .call()
        },
        { (*rl.borrow()).guard } as i32
    );
    {
        Slot__lambda_at_sizes_of_library_objects_cpp_93_12__::end(LvalueRef::bind(rl.as_pointer()))
    };
    0
}
pub fn make_exception_ptr_70(object: ParameterObject<std_future_error>) -> ExceptionPtr {
    let object = object.as_pointer();
    match ::libcc2rs::catch::<()>(&["..."], || {
        ::libcc2rs::throw(
            {
                let __p = Ptr::alloc(<std_future_error as ZeroInitialization>::zero_init());
                std_future_error::constructor_3(__p.clone(), LvalueRef::bind((object).clone()));
                __p
            },
            "std::future_error",
            [
                ("St12future_error", |__p| Box::new(__p)),
                ("St11logic_error", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))
                }),
                ("St9exception", |__p| {
                    Box::new((__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            return libcc2rs::current_exception();
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub fn type_info_of_1(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_250> = (*first_251.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if {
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
                } == 0
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = field!(node, next).cloned();
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_250 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_251.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_251.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_251.with(Value::clone).borrow(), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_250 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_250>,
}
libcc2rs::shared_static!(
    static first_251: Value<Ptr<Node_250>> = Rc::new(RefCell::new(Ptr::<Node_250>::null()));
);
pub fn allocator_allocate_252(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_253(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<bool> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_254(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_255(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub fn allocator_construct_256(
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
pub fn allocator_construct_257(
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
pub fn allocator_construct_258(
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
pub fn allocator_construct_259(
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
pub fn allocator_destroy_260(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_261(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_262(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_263(
    _a0: LvalueRef<Const<CxxAllocator<bool>>>,
    _a1: LvalueRef<Const<CxxAllocator<bool>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_thread_id {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__true_ {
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
pub struct std_is_array_std___cpp2rust_future_state_int__ {}
libcc2rs::foreign_struct!(std_is_array_std___cpp2rust_future_state_int__);
libcc2rs::foreign_struct!(__pthread_cond_s);
libcc2rs::foreign_struct!(__atomic_wide_counter);
libcc2rs::foreign_struct!(anon_2);
impl Destructible for std___cpp2rust_union_false__std_basic_string_char__ {
    fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std___cpp2rust_union_false__std_basic_string_char__::destroy is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_char__int__char_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_char__int__char_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_char__int__char_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_char__int__char_::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_lock_std_mutex_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_lock_std_mutex_::move_assign is never defined")
    }
}
impl MoveAssignable
    for std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_std___cpp2rust_thread_main__std_default_delete_std___cpp2rust_thread_main__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = npos_44.with(|_| ());
    let _ = trivial__89.with(|_| ());
    let _ = trivial__92.with(|_| ());
    let _ = trivial__95.with(|_| ());
    let _ = trivial__98.with(|_| ());
    let _ = trivial__101.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_90.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_93.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_96.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_99.with(|_| ());
    let _ = cpp2rust_is_trivial_optional_102.with(|_| ());
    let _ = variant_npos_128.with(|_| ());
    let _ = __trivial_129.with(|_| ());
    let _ = __copies_132.with(|_| ());
    let _ = __moves_135.with(|_| ());
    let _ = __copy_assigns_138.with(|_| ());
    let _ = __move_assigns_141.with(|_| ());
    let _ = __trivial_148.with(|_| ());
    let _ = __copies_151.with(|_| ());
    let _ = __moves_154.with(|_| ());
    let _ = __copy_assigns_157.with(|_| ());
    let _ = __move_assigns_160.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_163.with(|_| ());
    let _ = __cpp2rust_moves_into_variant_165.with(|_| ());
    let _ = __cpp2rust_is_made_first_167.with(|_| ());
    let _ = __cpp2rust_is_made_first_171.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_131.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_130.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_150.with(|_| ());
    let _ = __cpp2rust_is_trivial_alternative_149.with(|_| ());
}
