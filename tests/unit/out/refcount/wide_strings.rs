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
pub struct std_reverse_iterator_const_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_const_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = Ptr<u16>;
    type Reference = LvalueRef<Const<u16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char32_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u32>,
}
impl std_reverse_iterator_const_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<Const<u32>>;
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
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        let mut position: Ptr<i32> = this.with(|__s| __s.base_.clone());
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
pub struct std_reverse_iterator_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_char16_t_ptr_ {
    pub fn constructor_2(this: Ptr<Self>, mut base: Ptr<u16>) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u16> {
        let this = this.const_cast();
        let mut position: Ptr<u16> = this.with(|__s| __s.base_.clone());
        position.prefix_dec();
        return LvalueRef::bind(position);
    }
    pub fn operator_inc_8(this: LvalueRef<Self>) -> LvalueRef<std_reverse_iterator_char16_t_ptr_> {
        let this = this.as_pointer();
        field!(this, base_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = Ptr<u16>;
    type Reference = LvalueRef<u16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char32_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u32>,
}
impl std_reverse_iterator_char32_t_ptr_ {
    pub fn constructor_2(this: Ptr<Self>, mut base: Ptr<u32>) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u32> {
        let this = this.const_cast();
        let mut position: Ptr<u32> = this.with(|__s| __s.base_.clone());
        position.prefix_dec();
        return LvalueRef::bind(position);
    }
    pub fn operator_inc_8(this: LvalueRef<Self>) -> LvalueRef<std_reverse_iterator_char32_t_ptr_> {
        let this = this.as_pointer();
        field!(this, base_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<u32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false__ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true__ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false__ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true__ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false__ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true__ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_wchar_t_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_wchar_t_ptr_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_reverse_iterator_wchar_t_ptr_::base(LvalueRef::bind((a).clone())) }) } != {
        ({ std_reverse_iterator_wchar_t_ptr_::base(LvalueRef::bind((b).clone())) })
    });
}
pub fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator_char16_t_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_char16_t_ptr_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_reverse_iterator_char16_t_ptr_::base(LvalueRef::bind((a).clone())) }) } != {
        ({ std_reverse_iterator_char16_t_ptr_::base(LvalueRef::bind((b).clone())) })
    });
}
pub fn operator_ne_2(
    a: LvalueRef<Const<std_reverse_iterator_char32_t_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_char32_t_ptr_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_reverse_iterator_char32_t_ptr_::base(LvalueRef::bind((a).clone())) }) } != {
        ({ std_reverse_iterator_char32_t_ptr_::base(LvalueRef::bind((b).clone())) })
    });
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
pub struct std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{}
impl std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        b: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ operator_eq_3(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
}
impl std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        b: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ operator_lt_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___
{}
impl std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        b: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ operator_lt_5(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___
{}
impl std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        b: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ operator_lt_6(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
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
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_10 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_11 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> >>, args: LvalueRef<Const<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_12 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> >>, args: RvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_13 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>)> >>, args: LvalueRef<Const<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_14 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>)> >>, args: RvalueRef<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_15 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>)> >>, args: LvalueRef<Const<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_16 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>)> >>, args: RvalueRef<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_17 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> >>, args: LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_18 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> >>, args: RvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_19(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
                Value<i32>,
            )>,
        >,
    >,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >,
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
pub fn __cpp2rust_delete_20(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >,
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
pub fn __cpp2rust_delete_21(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >,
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
pub fn __cpp2rust_delete_22(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
                Value<i32>,
            )>,
        >,
    >,
    mut object : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >,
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
pub fn __cpp2rust_copied_23(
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
pub fn __cpp2rust_copied_24(
    __return: Ptr<CxxAllocator<u16>>,
    allocator: LvalueRef<Const<CxxAllocator<u16>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_25(
    __return: Ptr<CxxAllocator<u32>>,
    allocator: LvalueRef<Const<CxxAllocator<u32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_26(
    __return: Ptr<
        CxxAllocator<(
            Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
            Value<i32>,
        )>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
                Value<i32>,
            )>,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_27(
    __return: Ptr<
        CxxAllocator<(
            Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
            Value<i32>,
        )>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_28(
    __return: Ptr<
        CxxAllocator<(
            Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
            Value<i32>,
        )>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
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
    a: LvalueRef<Const<CxxAllocator<u16>>>,
    b: LvalueRef<Const<CxxAllocator<u16>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_31(
    a: LvalueRef<Const<CxxAllocator<u32>>>,
    b: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_32(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
                Value<i32>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
                Value<i32>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_33(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_34(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_35(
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
pub fn __cpp2rust_takes_memory_36(
    a: LvalueRef<Const<CxxAllocator<u16>>>,
    b: LvalueRef<Const<CxxAllocator<u16>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_37(
    a: LvalueRef<Const<CxxAllocator<u32>>>,
    b: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_38(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
                Value<i32>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
                Value<i32>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_39(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_40(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_41(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_42(
    allocator: LvalueRef<CxxAllocator<u16>>,
    other: LvalueRef<CxxAllocator<u16>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_43(
    allocator: LvalueRef<CxxAllocator<u32>>,
    other: LvalueRef<CxxAllocator<u32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_44(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
            Value<i32>,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
            Value<i32>,
        )>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_45(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
            Value<i32>,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
            Value<i32>,
        )>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_46(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
            Value<i32>,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
            Value<i32>,
        )>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_47(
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
pub fn __cpp2rust_replaces_allocator_48(
    a: LvalueRef<Const<CxxAllocator<u16>>>,
    b: LvalueRef<Const<CxxAllocator<u16>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_replaces_allocator_49(
    a: LvalueRef<Const<CxxAllocator<u32>>>,
    b: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_50(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_51(
    allocator: LvalueRef<CxxAllocator<u16>>,
    other: LvalueRef<Const<CxxAllocator<u16>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_52(
    allocator: LvalueRef<CxxAllocator<u32>>,
    other: LvalueRef<Const<CxxAllocator<u32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_53(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
            Value<i32>,
        )>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
                Value<i32>,
            )>,
        >,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_54(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
            Value<i32>,
        )>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_55(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
            Value<i32>,
        )>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<(
                Value<
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                >,
                Value<i32>,
            )>,
        >,
    >,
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
pub struct std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_ { pub fn key ( value: LvalueRef<Const<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >>, ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_ { pub fn key ( value: LvalueRef<Const<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >>, ) -> LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_ { pub fn key ( value: LvalueRef<Const<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >>, ) -> LvalueRef<Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_22 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_19 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_20 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_21 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, node)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()), RvalueRef::bind((key ).clone() )) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (
        Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        Value<i32>,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()), RvalueRef::bind((key ).clone() )) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (
        Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        Value<i32>,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()), RvalueRef::bind((key ).clone() )) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (
        Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        Value<i32>,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
pub fn __cpp2rust_tree_next_56(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((link.with(|__s| __s.right.clone())).is_null()) {
        link = link.with(|__s| __s.right.clone());
        'loop_: while !((link.with(|__s| __s.left.clone())).is_null()) {
            link = link.with(|__s| __s.left.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return if ({ link.with(|__s| __s.right.clone()) } != { (parent).clone() }) {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_57(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (link.with(|__s| __s.red))
        && (((link.with(|__s| __s.parent.clone())).is_null())
            || ({
                link.with(|__s| __s.parent.clone())
                    .with(|__s| __s.parent.clone())
            } == { (link).clone() }))
    {
        return link.with(|__s| __s.right.clone());
    }
    if !((link.with(|__s| __s.left.clone())).is_null()) {
        link = link.with(|__s| __s.left.clone());
        'loop_: while !((link.with(|__s| __s.right.clone())).is_null()) {
            link = link.with(|__s| __s.right.clone());
        }
        return link;
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.parent.clone());
    'loop_: while ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        link = (parent).clone();
        parent = parent.with(|__s| __s.parent.clone());
    }
    return parent;
}
pub fn __cpp2rust_tree_replace_58(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = from.with(|__s| __s.parent.clone());
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((to).clone());
    } else if ({ (from).clone() } == { parent.with(|__s| __s.left.clone()) }) {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_59(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_58((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_60(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_58((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_61(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if ({ (parent).clone() } == { (header).clone() }) {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.left.clone()) }) {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if ({ (parent).clone() } == { header.with(|__s| __s.right.clone()) }) {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { header.with(|__s| __s.parent.clone()) })
        && (link.with(|__s| __s.parent.clone()).with(|__s| __s.red))
    {
        parent = link.with(|__s| __s.parent.clone());
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = parent.with(|__s| __s.parent.clone());
        let mut parent_left: bool =
            ({ (parent).clone() } == { grandparent.with(|__s| __s.left.clone()) });
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            grandparent.with(|__s| __s.right.clone())
        } else {
            grandparent.with(|__s| __s.left.clone())
        };
        if (!((uncle).is_null())) && (uncle.with(|__s| __s.red)) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if ({ (link).clone() } == { parent.with(|__s| __s.right.clone()) }) {
                ({ __cpp2rust_tree_rotate_left_59((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_60((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_60((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_59((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_56 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_56 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_56 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_56 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_56 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_56 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_62(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_63(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_ne_64(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        Value<i32>,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_26 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__lower_bound_79_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_62 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_wchar_t___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_57 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_61 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_wchar_t___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_wchar_t___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_wchar_t___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_53 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_38 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_44 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_:
        std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        Value<i32>,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_27 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__lower_bound_79_class_std_basic_string_char16_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_63 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_3.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_4: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_4 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char16_t___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_57 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_61 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ = ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_5: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_5, ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_5.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char16_t___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char16_t_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_char16_t___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char16_t___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char16_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_54 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_39 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_45 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_:
        std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        Value<i32>,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_28 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__lower_bound_79_class_std_basic_string_char32_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_6: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_6 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_64 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_7: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char32_t___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_57 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_61 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ = ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_8: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_8, ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_8.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char32_t___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char32_t_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_char32_t___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char32_t___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char32_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_55 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_40 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_46 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_wchar_t___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___,
}
impl std_map_std_basic_string_wchar_t___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_> for std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ {  fn upcast(__p: Ptr< std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___> for std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ > ) -> Ptr< std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___>(offset_of_field!(std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___, __base))) } }
impl std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_10: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(((*((*temporary!(__tmp_10, ( { std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_10.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_>, Value<bool>) > , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::__try_emplace_12_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_wchar_t_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_>, Value<bool>) > , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_11: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_11 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_wchar_t_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_11.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char16_t___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_:
        std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___,
}
impl std_map_std_basic_string_char16_t___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_> for std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___> for std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ > ) -> Ptr< std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___>(offset_of_field!(std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___, __base))) } }
impl std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_13: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_12: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(((*((*temporary!(__tmp_13, ( { std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_13.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_>, Value<bool>) > , key: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::__try_emplace_12_class_std_basic_string_char16_t_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char16_t_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_>, Value<bool>) > , key: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_14: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_14 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char16_t_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char32_t___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_:
        std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___,
}
impl std_map_std_basic_string_char32_t___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_> for std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ {  fn upcast(__p: Ptr< std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___> for std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ > ) -> Ptr< std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___>(offset_of_field!(std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___, __base))) } }
impl std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::constructor_1(field_ptr!(this, __base)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_16: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(((*((*temporary!(__tmp_16, ( { std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_16.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_>, Value<bool>) > , key: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::__try_emplace_12_class_std_basic_string_char32_t_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_char32_t_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_>, Value<bool>) > , key: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_17: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_17 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char32_t_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_17.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
}
impl std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let chars = chars.const_cast();
        let self_: Ptr<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        > = (chars).clone();
        return {
            temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash((&(*temporary!(__tmp_18 = Rc::new(RefCell::new({ let mut __tmp_19 = { ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((self_ ).clone()) , ) } ) .reinterpret_cast::<i8>()  };let mut __tmp_20 = { ( ( ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind((self_ ).clone()) , ) } ) as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<i32>() as u64 ) ) as usize )  }; let mut __v = Vec::with_capacity((__tmp_20 ) + 1); (__tmp_19 ).with_slice((__tmp_20 ), |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ))) .upgrade().deref()) ))
        };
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u16>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u16>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u32>, mut n: usize) {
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
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        });
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_2(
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_class_std_reverse_iterator_wchar_t_ptr__void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        });
    }
}
libcc2rs::shared_static!(
    pub static npos_68: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_add_69(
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
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__concat(
            __return.clone(),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((a ).clone()) , )
            }),
            a.with(|__s| __s.size_),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((b ).clone()) , )
            }),
            b.with(|__s| __s.size_),
        )
    });
    return;
}
pub fn operator_add_70(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut a: Ptr<i32>,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let b = b.const_cast();
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__concat(
            __return.clone(),
            (a).clone(),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (a ).clone() , )
            }),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((b ).clone()) , )
            }),
            b.with(|__s| __s.size_),
        )
    });
    return;
}
pub fn operator_add_71(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: i32,
) {
    let a = a.const_cast();
    let b: Value<i32> = Rc::new(RefCell::new(b));
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__concat(
            __return.clone(),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((a ).clone()) , )
            }),
            a.with(|__s| __s.size_),
            (b.as_pointer()),
            1_usize,
        )
    });
    return;
}
pub fn operator_add_72(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    a: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut b: Ptr<i32>,
) {
    let a = a.as_pointer();
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(__return.clone(), RvalueRef::bind((( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_57 ( LvalueRef::bind((a ).clone()) , (b ).clone() , ) } ) ).as_pointer() )) ;
    return;
}
pub fn operator_eq_3(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.size_) } == { b.with(|__s| __s.size_) })
        && (({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) == 0);
}
pub fn operator_ne_73(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut b: Ptr<i32>,
) -> bool {
    let a = a.const_cast();
    return (({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_148(
            LvalueRef::bind((a).clone()),
            b,
        )
    }) != 0);
}
pub fn operator_lt_4(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) < 0);
}
pub fn swap_74(
    a: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    b: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::swap(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
pub type anon_75 = usize;
pub const anon_75___local: anon_75 = 3;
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
            temporary!(__tmp_21: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_21, ( { __cpp2rust_copied_23 ( __tmp_21.as_pointer() , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , )
                }),
                other.with(|__s| __s.size_),
            )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, data_).write(other.with(|__s| __s.data_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, capacity_).write(other.with(|__s| __s.capacity_));
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
                LvalueRef::bind((other).clone()),
            )
        });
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
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                }),
            )
        });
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
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                n,
                c,
            )
        });
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        list: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let list = list.as_pointer();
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
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                ({ (*list.upgrade().deref()).begin() }),
                { (*list.upgrade().deref()).size() },
            )
        });
    }
    pub fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_75 ( LvalueRef::bind(this.clone()) , chars , ) } ) ).as_pointer() ) ;
    }
    pub fn operator_assign_20(
        this: LvalueRef<Self>,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_77 ( LvalueRef::bind(this.clone()) , 1_usize , c , ) } ) ).as_pointer() ) ;
    }
    pub fn operator_assign_21(
        this: LvalueRef<Self>,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let list = list.as_pointer();
        let this = this.as_pointer();
        {
            temporary!(__tmp_22: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return LvalueRef ::bind ( (( { temporary!(__tmp_22 = Rc::new(RefCell::new(((*list.upgrade().deref()) ).clone() ))); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_79 ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_22.as_pointer()) , ) } ) ).as_pointer() );
        };
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((this.with(|__s| __s.size_)) as isize);
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((this.with(|__s| __s.size_)) as isize);
    }
    pub fn rbegin_28(this: LvalueRef<Self>) -> std_reverse_iterator_wchar_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_wchar_t_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_wchar_t_ptr_::constructor_2(
                __v.as_pointer(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26 ( LvalueRef::bind(this.clone()) , )
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend_30(this: LvalueRef<Self>) -> std_reverse_iterator_wchar_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_wchar_t_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_wchar_t_ptr_::constructor_2(
                __v.as_pointer(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_75___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_75___local as usize)
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.size_) == 0_usize);
    }
    pub fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: i32) {
        let this = this.as_pointer();
        if (n > this.with(|__s| __s.size_)) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this.clone()) , ( n ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) , c , )
            });
        } else {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , n , )
            });
        }
    }
    pub fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
                LvalueRef::bind(this.clone()),
                n,
                0_i32,
            )
        });
    }
    pub fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if (n > this.with(|__s| __s.capacity_)) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) , n , )
            });
        }
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        });
    }
    pub fn at_50(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        if (pos >= this.with(|__s| __s.size_)) {
            ({
                throwing___throw_out_of_range_76(Ptr::<i8>::from_string_literal(
                    b"basic_string::at",
                ))
            });
        }
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((pos) as isize));
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<i32> = ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (this.with(|__s| __s.size_)).wrapping_add(n),
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            });
        } else {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_57(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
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
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , ) } ) , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(
                        this.with(|__s| __s.data_.clone()),
                        (this.with(|__s| __s.size_)).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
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
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
    }
    pub fn operator_add_assign_66(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_57 ( LvalueRef::bind(this.clone()) , chars , ) } ) ).as_pointer() ) ;
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        });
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
        return LvalueRef::bind(if (this == (other)) {
            (this).clone()
        } else {
            ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() )
        });
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            if ({
                __cpp2rust_takes_memory_35(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
                });
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind(this.clone()) , )
                });
                ({
                    __cpp2rust_move_allocator_41(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                });
            } else {
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
                });
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear ( LvalueRef::bind((other ).clone()) , )
                });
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
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , this .with(|__s| __s . size_ ) , chars , n , ) } ) ).as_pointer() ) ;
    }
    pub fn assign_75(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn assign_77(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear(
                LvalueRef::bind(this.clone()),
            )
        });
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this.clone()) , n , c , ) } ) ).as_pointer() ) ;
    }
    pub fn assign_79(
        this: LvalueRef<Self>,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let list = list.as_pointer();
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) , ({ ((*list.upgrade().deref()) ).begin() }) , { ((*list.upgrade().deref()) ).size()  } , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        });
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , pos , 0_usize , chars , n , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_82 ( LvalueRef::bind(this.clone()) , pos , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_85(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut other_pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind((other).clone()),
                other_pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        });
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_82 ( LvalueRef::bind(this.clone()) , pos , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) . offset ( ( other_pos ) as isize ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit ( LvalueRef::bind((other ).clone()) , other_pos , n , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_24: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_23: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { temporary!(__tmp_23, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(__tmp_23.as_pointer(), n , c , LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_84 ( LvalueRef::bind(this.clone()) , pos , LvalueRef ::bind ( __tmp_23.as_pointer() ) , ) } ) ).as_pointer()
        });
    }
    pub fn insert_88(
        this: LvalueRef<Self>,
        mut position: Ptr<i32>,
        mut n: usize,
        mut c: i32,
    ) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut pos: usize = ((((position).clone()
            - ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
            })) as i64) as usize);
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86(
                LvalueRef::bind(this.clone()),
                pos,
                n,
                c,
            )
        });
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((pos) as isize);
    }
    pub fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        });
        n = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        });
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    this.with(|__s| __s.data_.clone()).offset((pos) as isize),
                    this.with(|__s| __s.data_.clone())
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((this.with(|__s| __s.size_)).wrapping_sub(pos)).wrapping_sub(n),
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn erase_95(this: LvalueRef<Self>, mut first: Ptr<i32>, mut last: Ptr<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut pos: usize = ((((first).clone()
            - ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
            })) as i64) as usize);
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_93(
                LvalueRef::bind(this.clone()),
                pos,
                ((((last).clone() - (first).clone()) as i64) as usize),
            )
        });
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((pos) as isize);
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
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        });
        n = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        });
        if (chars_n == 0_usize) {
            return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_93 ( LvalueRef::bind(this.clone()) , pos , n , ) } ) ).as_pointer() ) ;
        }
        let mut size: usize = ((this.with(|__s| __s.size_)).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size > this.with(|__s| __s.capacity_)) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            })
        } else {
            this.with(|__s| __s.capacity_)
        };
        let mut replaced: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (replaced).clone(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , )
                }),
                pos,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_97(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , pos , n , (chars ).clone() , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(old, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(RvalueRef::bind((other ).clone() )));
        assign!(other = RvalueRef(*this));
        assign!(*this = RvalueRef(old));
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        'loop_: while (pos <= this.with(|__s| __s.size_))
            && (n <= (this.with(|__s| __s.size_)).wrapping_sub(pos))
        {
            'for_body: {
                if ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has_at ( LvalueRef::bind(this.clone()) , pos , (chars ).clone() , n , )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub fn rfind_117(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        if (n > this.with(|__s| __s.size_)) {
            return (18446744073709551615 as usize);
        }
        pos = if (pos < (this.with(|__s| __s.size_)).wrapping_sub(n)) {
            pos
        } else {
            (this.with(|__s| __s.size_)).wrapping_sub(n)
        };
        'loop_: while true {
            'for_body: {
                if ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has_at ( LvalueRef::bind(this.clone()) , pos , (chars ).clone() , n , )
                }) {
                    return pos;
                }
                if (pos == 0_usize) {
                    return (18446744073709551615 as usize);
                }
            }
            pos.prefix_dec();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn find_first_of_118(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__find_first ( LvalueRef::bind(this.clone()) , chars , pos , n , true , )
        });
    }
    pub fn find_first_not_of_119(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__find_first ( LvalueRef::bind(this.clone()) , chars , pos , n , false , )
        });
    }
    pub fn find_last_of_120(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__find_last(
                LvalueRef::bind(this.clone()),
                chars,
                pos,
                n,
                true,
            )
        });
    }
    pub fn find_last_not_of_121(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__find_last(
                LvalueRef::bind(this.clone()),
                chars,
                pos,
                n,
                false,
            )
        });
    }
    pub fn find_123(this: LvalueRef<Const<Self>>, mut chars: Ptr<i32>, mut pos: usize) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_116(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                pos,
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                }),
            )
        });
    }
    pub fn find_124(this: LvalueRef<Const<Self>>, c: i32, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_116(
                LvalueRef::bind(this.clone()),
                (c.as_pointer()),
                pos,
                1_usize,
            )
        });
    }
    pub fn rfind_126(this: LvalueRef<Const<Self>>, mut chars: Ptr<i32>, mut pos: usize) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rfind_117(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                pos,
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                }),
            )
        });
    }
    pub fn find_first_of_129(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_first_of_118 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_first_not_of_132(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_first_not_of_119 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_last_of_135(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_last_of_120 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_last_not_of_138(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_last_not_of_121 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        mut pos: usize,
        mut n: usize,
    ) {
        let this = this.const_cast();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::substr"),
            )
        });
        {
            temporary!(__tmp_25: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_9(__return.clone(), ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit ( LvalueRef::bind(this.clone()) , pos , n , ) } ) , LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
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
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                }),
                this.with(|__s| __s.size_),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , )
                }),
                other.with(|__s| __s.size_),
            )
        });
    }
    pub fn compare_148(this: LvalueRef<Const<Self>>, mut chars: Ptr<i32>) -> i32 {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                }),
                this.with(|__s| __s.size_),
                (chars).clone(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                }),
            )
        });
    }
    pub fn compare_149(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i32>,
        mut chars_n: usize,
    ) -> i32 {
        let this = this.const_cast();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::compare"),
            )
        });
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit ( LvalueRef::bind(this.clone()) , pos , n , ) } ) , chars , chars_n , )
        });
    }
    pub fn compare_150(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i32>,
    ) -> i32 {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_149(
                LvalueRef::bind(this.clone()),
                pos,
                n,
                (chars).clone(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                }),
            )
        });
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_26: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_26 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_77(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_26.as_pointer()),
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
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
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
                    if ({
                        char_traits_lt_78(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_78(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (a_n < b_n) {
            -1_i32
        } else {
            if (a_n > b_n) { 1 } else { 0 }
        };
    }
    fn __concat(
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        mut a: Ptr<i32>,
        mut a_n: usize,
        mut b: Ptr<i32>,
        mut b_n: usize,
    ) {
        object!(string, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::reserve_44(
                LvalueRef::bind(string.as_pointer()),
                (a_n).wrapping_add(b_n),
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(string.as_pointer()),
                (a).clone(),
                a_n,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(string.as_pointer()),
                (b).clone(),
                b_n,
            )
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __return.clone(),
            RvalueRef::bind(string.as_pointer()),
        );
        return;
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if (pos > this.with(|__s| __s.size_)) {
            ({ throwing___throw_out_of_range_76((what).clone()) });
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if (n < (this.with(|__s| __s.size_)).wrapping_sub(pos)) {
            n
        } else {
            (this.with(|__s| __s.size_)).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_i32);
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
        if ({
            __cpp2rust_same_allocator_29(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            field!(this, data_).write(other.with(|__s| __s.data_.clone()));
            field!(this, size_).write(other.with(|__s| __s.size_));
            field!(this, capacity_).write(other.with(|__s| __s.capacity_));
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind((other ).clone()) , )
            });
        } else {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear(
                    LvalueRef::bind((other).clone()),
                )
            });
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if (n
            > ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this.clone()) , )
            }))
        {
            ({
                throwing___throw_length_error_79(Ptr::<i8>::from_string_literal(
                    b"basic_string::_M_create",
                ))
            });
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_75___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        });
        let mut grown: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (grown).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i32> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (moved).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> bool {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    if !({
                        char_traits_eq_77(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone())
                                    .offset(((pos).wrapping_add(i)) as isize),
                            ),
                            LvalueRef::bind(chars.offset((i) as isize)),
                        )
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    fn __has(mut chars: Ptr<i32>, mut n: usize, c: i32) -> bool {
        let c: Value<i32> = Rc::new(RefCell::new(c));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    if ({
                        char_traits_eq_77(
                            LvalueRef::bind(chars.offset((i) as isize)),
                            LvalueRef::bind(c.as_pointer()),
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
    fn __find_first(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = this.const_cast();
        'loop_: while (pos < this.with(|__s| __s.size_)) {
            'for_body: {
                if ({
                    (({
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has ( (chars ).clone() , n , ( elem!(this .with(|__s| __s . data_ .clone()) , pos ) .read() ) , )
                    }) as i32)
                } == { (in_ as i32) })
                {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    fn __find_last(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i32>,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = this.const_cast();
        {
            let mut i: usize = if (pos < this.with(|__s| __s.size_)) {
                (pos).wrapping_add(1_usize)
            } else {
                this.with(|__s| __s.size_)
            };
            'loop_: while (i > 0_usize) {
                'for_body: {
                    if ({
                        (({
                            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has ( (chars ).clone() , n , ( elem!(this .with(|__s| __s . data_ .clone()) , ( i ) . wrapping_sub ( 1_usize ) ) .read() ) , )
                        }) as i32)
                    } == { (in_ as i32) })
                    {
                        return (i).wrapping_sub(1_usize);
                    }
                }
                i.prefix_dec();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            'for_body: {
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) , ( ( first .read() ) as i32 ) , )
                });
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) } ) ).as_pointer() ) ;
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
        'loop_: while ({
            operator_ne_0(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            'for_body: {
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) , ((( { std_reverse_iterator_wchar_t_ptr_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).as_pointer().read()) , )
                });
            }
            std_reverse_iterator_wchar_t_ptr_::operator_inc_8(LvalueRef::bind(first.as_pointer()));
        }
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) } ) ).as_pointer() ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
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
        if (this != (other)) {
            if ({
                __cpp2rust_replaces_allocator_47(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
                });
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind(this.clone()) , )
                });
            }
            ({
                __cpp2rust_copy_allocator_50(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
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
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_73 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
    }
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: std_reverse_iterator_char16_t_ptr_,
        mut last: std_reverse_iterator_char16_t_ptr_,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_61_class_std_reverse_iterator_char16_t_ptr__void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        });
    }
}
libcc2rs::shared_static!(
    pub static npos_80: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_add_81(
    __return: Ptr<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__concat(
            __return.clone(),
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((a ).clone()) , )
            }),
            a.with(|__s| __s.size_),
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((b ).clone()) , )
            }),
            b.with(|__s| __s.size_),
        )
    });
    return;
}
pub fn operator_add_82(
    __return: Ptr<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    mut a: Ptr<u16>,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) {
    let b = b.const_cast();
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__concat(
            __return.clone(),
            (a).clone(),
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (a ).clone() , )
            }),
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((b ).clone()) , )
            }),
            b.with(|__s| __s.size_),
        )
    });
    return;
}
pub fn operator_add_83(
    __return: Ptr<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: u16,
) {
    let a = a.const_cast();
    let b: Value<u16> = Rc::new(RefCell::new(b));
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__concat(
            __return.clone(),
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((a ).clone()) , )
            }),
            a.with(|__s| __s.size_),
            (b.as_pointer()),
            1_usize,
        )
    });
    return;
}
pub fn operator_add_84(
    __return: Ptr<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    a: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    mut b: Ptr<u16>,
) {
    let a = a.as_pointer();
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(__return.clone(), RvalueRef::bind((( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_57 ( LvalueRef::bind((a ).clone()) , (b ).clone() , ) } ) ).as_pointer() )) ;
    return;
}
pub fn operator_eq_85(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.size_) } == { b.with(|__s| __s.size_) })
        && (({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_147 ( LvalueRef::bind((a ).clone()) , LvalueRef ::bind ( (b ).clone() ) , )
        }) == 0);
}
pub fn operator_ne_86(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    mut b: Ptr<u16>,
) -> bool {
    let a = a.const_cast();
    return (({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_148(
            LvalueRef::bind((a).clone()),
            b,
        )
    }) != 0);
}
pub fn operator_lt_5(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_147(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) < 0);
}
pub type anon_87 = usize;
pub const anon_87___local: anon_87 = 7;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u16>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u16,
    #[offset(26)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u16>,
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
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
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_27: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_27, ( { __cpp2rust_copied_24 ( __tmp_27.as_pointer() , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, data_).write(other.with(|__s| __s.data_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, capacity_).write(other.with(|__s| __s.capacity_));
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind((other ).clone()) , )
        });
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<u16>,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        mut n: usize,
        mut c: u16,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60 ( LvalueRef::bind(this.clone()) , n , c , )
        });
    }
    pub fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_75 ( LvalueRef::bind(this.clone()) , chars , ) } ) ).as_pointer() ) ;
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<u16> {
        let this = this.as_pointer();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<u16> {
        let this = this.as_pointer();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((this.with(|__s| __s.size_)) as isize);
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) ;
    }
    pub fn rbegin_28(this: LvalueRef<Self>) -> std_reverse_iterator_char16_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_char16_t_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_char16_t_ptr_::constructor_2(
                __v.as_pointer(),
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_26 ( LvalueRef::bind(this.clone()) , )
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend_30(this: LvalueRef<Self>) -> std_reverse_iterator_char16_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_char16_t_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_char16_t_ptr_::constructor_2(
                __v.as_pointer(),
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<u16>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_87___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_87___local as usize)
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.size_) == 0_usize);
    }
    pub fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: u16) {
        let this = this.as_pointer();
        if (n > this.with(|__s| __s.size_)) {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60 ( LvalueRef::bind(this.clone()) , ( n ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) , c , )
            });
        } else {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , n , )
            });
        }
    }
    pub fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::resize_41 ( LvalueRef::bind(this.clone()) , n , 0_u16 , )
        });
    }
    pub fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if (n > this.with(|__s| __s.capacity_)) {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(this.clone()) , n , )
            });
        }
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , 0_usize , )
        });
    }
    pub fn at_50(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<u16> {
        let this = this.as_pointer();
        if (pos >= this.with(|__s| __s.size_)) {
            ({
                throwing___throw_out_of_range_76(Ptr::<i8>::from_string_literal(
                    b"basic_string::at",
                ))
            });
        }
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((pos) as isize));
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<u16> = ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) , (chars ).clone() , n , )
            });
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            });
        } else {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) , (chars ).clone() , n , )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_57(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , ) } ) , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(
                        this.with(|__s| __s.data_.clone()),
                        (this.with(|__s| __s.size_)).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if (n != 0_usize) {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_65(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
    }
    pub fn operator_add_assign_66(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_57 ( LvalueRef::bind(this.clone()) , chars , ) } ) ).as_pointer() ) ;
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u16) {
        let this = this.as_pointer();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
        });
    }
    pub fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(if (this == (other)) {
            (this).clone()
        } else {
            ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_74 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() )
        });
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            if ({
                __cpp2rust_takes_memory_36(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
                });
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind(this.clone()) , )
                });
                ({
                    __cpp2rust_move_allocator_42(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                });
            } else {
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_74 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
                });
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::clear ( LvalueRef::bind((other ).clone()) , )
                });
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , this .with(|__s| __s . size_ ) , chars , n , ) } ) ).as_pointer() ) ;
    }
    pub fn assign_75(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_74 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: Ptr<u16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        });
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::replace_96 ( LvalueRef::bind(this.clone()) , pos , 0_usize , chars , n , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_82 ( LvalueRef::bind(this.clone()) , pos , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_85(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        mut other_pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
                LvalueRef::bind((other).clone()),
                other_pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        });
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_82 ( LvalueRef::bind(this.clone()) , pos , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) . offset ( ( other_pos ) as isize ) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit ( LvalueRef::bind((other ).clone()) , other_pos , n , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_29: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_28: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { temporary!(__tmp_28, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_11(__tmp_28.as_pointer(), n , c , LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_84 ( LvalueRef::bind(this.clone()) , pos , LvalueRef ::bind ( __tmp_28.as_pointer() ) , ) } ) ).as_pointer()
        });
    }
    pub fn insert_88(
        this: LvalueRef<Self>,
        mut position: Ptr<u16>,
        mut n: usize,
        mut c: u16,
    ) -> Ptr<u16> {
        let this = this.as_pointer();
        let mut pos: usize = ((((position).clone()
            - ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
            })) as i64) as usize);
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_86 ( LvalueRef::bind(this.clone()) , pos , n , c , )
        });
        return ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) ;
    }
    pub fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        });
        n = ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        });
        if (n != 0_usize) {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( pos ) as isize ) , this .with(|__s| __s . data_ .clone()) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
            });
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn erase_95(this: LvalueRef<Self>, mut first: Ptr<u16>, mut last: Ptr<u16>) -> Ptr<u16> {
        let this = this.as_pointer();
        let mut pos: usize = ((((first).clone()
            - ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
            })) as i64) as usize);
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::erase_93(
                LvalueRef::bind(this.clone()),
                pos,
                ((((last).clone() - (first).clone()) as i64) as usize),
            )
        });
        return ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) ;
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<u16>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        });
        n = ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        });
        if (chars_n == 0_usize) {
            return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::erase_93 ( LvalueRef::bind(this.clone()) , pos , n , ) } ) ).as_pointer() ) ;
        }
        let mut size: usize = ((this.with(|__s| __s.size_)).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size > this.with(|__s| __s.capacity_)) {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            })
        } else {
            this.with(|__s| __s.capacity_)
        };
        let mut replaced: Ptr<u16> = ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (replaced).clone(),
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind(this.clone()) , )
                }),
                pos,
            )
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , size , )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_97(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<u16>,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::replace_96 ( LvalueRef::bind(this.clone()) , pos , n , (chars ).clone() , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(old, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(RvalueRef::bind((other ).clone() )));
        assign!(other = RvalueRef(*this));
        assign!(*this = RvalueRef(old));
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<u16> {
        let this = this.as_pointer();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        'loop_: while (pos <= this.with(|__s| __s.size_))
            && (n <= (this.with(|__s| __s.size_)).wrapping_sub(pos))
        {
            'for_body: {
                if ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__has_at ( LvalueRef::bind(this.clone()) , pos , (chars ).clone() , n , )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub fn rfind_117(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        if (n > this.with(|__s| __s.size_)) {
            return (18446744073709551615 as usize);
        }
        pos = if (pos < (this.with(|__s| __s.size_)).wrapping_sub(n)) {
            pos
        } else {
            (this.with(|__s| __s.size_)).wrapping_sub(n)
        };
        'loop_: while true {
            'for_body: {
                if ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__has_at ( LvalueRef::bind(this.clone()) , pos , (chars ).clone() , n , )
                }) {
                    return pos;
                }
                if (pos == 0_usize) {
                    return (18446744073709551615 as usize);
                }
            }
            pos.prefix_dec();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn find_first_of_118(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__find_first ( LvalueRef::bind(this.clone()) , chars , pos , n , true , )
        });
    }
    pub fn find_first_not_of_119(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__find_first ( LvalueRef::bind(this.clone()) , chars , pos , n , false , )
        });
    }
    pub fn find_last_of_120(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__find_last ( LvalueRef::bind(this.clone()) , chars , pos , n , true , )
        });
    }
    pub fn find_last_not_of_121(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__find_last ( LvalueRef::bind(this.clone()) , chars , pos , n , false , )
        });
    }
    pub fn find_123(this: LvalueRef<Const<Self>>, mut chars: Ptr<u16>, mut pos: usize) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_116(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                pos,
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , )
                }),
            )
        });
    }
    pub fn find_124(this: LvalueRef<Const<Self>>, c: u16, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<u16> = Rc::new(RefCell::new(c));
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_116(
                LvalueRef::bind(this.clone()),
                (c.as_pointer()),
                pos,
                1_usize,
            )
        });
    }
    pub fn rfind_126(this: LvalueRef<Const<Self>>, mut chars: Ptr<u16>, mut pos: usize) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::rfind_117 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_first_of_129(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_first_of_118 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_first_not_of_132(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_first_not_of_119 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_last_of_135(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_last_of_120 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_last_not_of_138(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_last_not_of_121 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
        mut pos: usize,
        mut n: usize,
    ) {
        let this = this.const_cast();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::substr"),
            )
        });
        {
            temporary!(__tmp_30: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_9(__return.clone(), ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit ( LvalueRef::bind(this.clone()) , pos , n , ) } ) , LvalueRef::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__compare ( ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) , this .with(|__s| __s . size_ ) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
        });
    }
    pub fn compare_148(this: LvalueRef<Const<Self>>, mut chars: Ptr<u16>) -> i32 {
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__compare ( ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) , this .with(|__s| __s . size_ ) , (chars ).clone() , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn compare_149(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<u16>,
        mut chars_n: usize,
    ) -> i32 {
        let this = this.const_cast();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::compare"),
            )
        });
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__compare ( ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit ( LvalueRef::bind(this.clone()) , pos , n , ) } ) , chars , chars_n , )
        });
    }
    pub fn compare_150(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<u16>,
    ) -> i32 {
        let this = this.const_cast();
        return ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_149 ( LvalueRef::bind(this.clone()) , pos , n , (chars ).clone() , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    fn __length(mut chars: Ptr<u16>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_31: Value<u16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_31 = Rc::new(RefCell::new(0_u16)));
                char_traits_eq_88(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_31.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<u16>, mut from: Ptr<u16>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    fn __compare(mut a: Ptr<u16>, mut a_n: usize, mut b: Ptr<u16>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if ({
                        char_traits_lt_89(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_89(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (a_n < b_n) {
            -1_i32
        } else {
            if (a_n > b_n) { 1 } else { 0 }
        };
    }
    fn __concat(
        __return: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
        mut a: Ptr<u16>,
        mut a_n: usize,
        mut b: Ptr<u16>,
        mut b_n: usize,
    ) {
        object!(string, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1());
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::reserve_44 ( LvalueRef::bind(string .as_pointer() ) , ( a_n ) . wrapping_add ( b_n ) , )
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(string .as_pointer() ) , (a ).clone() , a_n , )
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(string .as_pointer() ) , (b ).clone() , b_n , )
        });
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(__return.clone(), RvalueRef::bind(string .as_pointer() )) ;
        return;
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<u16> {
        let this = this.as_pointer();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if (pos > this.with(|__s| __s.size_)) {
            ({ throwing___throw_out_of_range_76((what).clone()) });
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if (n < (this.with(|__s| __s.size_)).wrapping_sub(pos)) {
            n
        } else {
            (this.with(|__s| __s.size_)).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_u16);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u16)
                    .collect::<Box<[u16]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u16>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            __cpp2rust_same_allocator_30(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            field!(this, data_).write(other.with(|__s| __s.data_.clone()));
            field!(this, size_).write(other.with(|__s| __s.size_));
            field!(this, capacity_).write(other.with(|__s| __s.capacity_));
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind((other ).clone()) , )
            });
        } else {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
            });
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::clear ( LvalueRef::bind((other ).clone()) , )
            });
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if (n
            > ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size ( LvalueRef::bind(this.clone()) , )
            }))
        {
            ({
                throwing___throw_length_error_79(Ptr::<i8>::from_string_literal(
                    b"basic_string::_M_create",
                ))
            });
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_87___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        });
        let mut grown: Ptr<u16> = ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (grown).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u16> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u16> = ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (moved).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: Ptr<u16>,
        mut n: usize,
    ) -> bool {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    if !({
                        char_traits_eq_88(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone())
                                    .offset(((pos).wrapping_add(i)) as isize),
                            ),
                            LvalueRef::bind(chars.offset((i) as isize)),
                        )
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    fn __has(mut chars: Ptr<u16>, mut n: usize, c: u16) -> bool {
        let c: Value<u16> = Rc::new(RefCell::new(c));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    if ({
                        char_traits_eq_88(
                            LvalueRef::bind(chars.offset((i) as isize)),
                            LvalueRef::bind(c.as_pointer()),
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
    fn __find_first(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = this.const_cast();
        'loop_: while (pos < this.with(|__s| __s.size_)) {
            'for_body: {
                if ({
                    (({
                        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__has ( (chars ).clone() , n , ( elem!(this .with(|__s| __s . data_ .clone()) , pos ) .read() ) , )
                    }) as i32)
                } == { (in_ as i32) })
                {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    fn __find_last(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u16>,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = this.const_cast();
        {
            let mut i: usize = if (pos < this.with(|__s| __s.size_)) {
                (pos).wrapping_add(1_usize)
            } else {
                this.with(|__s| __s.size_)
            };
            'loop_: while (i > 0_usize) {
                'for_body: {
                    if ({
                        (({
                            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__has ( (chars ).clone() , n , ( elem!(this .with(|__s| __s . data_ .clone()) , ( i ) . wrapping_sub ( 1_usize ) ) .read() ) , )
                        }) as i32)
                    } == { (in_ as i32) })
                    {
                        return (i).wrapping_sub(1_usize);
                    }
                }
                i.prefix_dec();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub fn append_61_class_std_reverse_iterator_char16_t_ptr__void(
        this: LvalueRef<Self>,
        first: std_reverse_iterator_char16_t_ptr_,
        last: std_reverse_iterator_char16_t_ptr_,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let first: Value<std_reverse_iterator_char16_t_ptr_> = Rc::new(RefCell::new(first));
        let last: Value<std_reverse_iterator_char16_t_ptr_> = Rc::new(RefCell::new(last));
        object!(chars, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1());
        'loop_: while ({
            operator_ne_1(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            'for_body: {
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) , ((( { std_reverse_iterator_char16_t_ptr_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).as_pointer().read()) , )
                });
            }
            std_reverse_iterator_char16_t_ptr_::operator_inc_8(LvalueRef::bind(first.as_pointer()));
        }
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) } ) ).as_pointer() ) ;
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            if ({
                __cpp2rust_replaces_allocator_48(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
                });
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind(this.clone()) , )
                });
            }
            ({
                __cpp2rust_copy_allocator_51(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_73 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
    }
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: std_reverse_iterator_char32_t_ptr_,
        mut last: std_reverse_iterator_char32_t_ptr_,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_class_std_reverse_iterator_char32_t_ptr__void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        });
    }
}
libcc2rs::shared_static!(
    pub static npos_90: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_add_91(
    __return: Ptr<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__concat(
            __return.clone(),
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((a ).clone()) , )
            }),
            a.with(|__s| __s.size_),
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((b ).clone()) , )
            }),
            b.with(|__s| __s.size_),
        )
    });
    return;
}
pub fn operator_add_92(
    __return: Ptr<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    mut a: Ptr<u32>,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) {
    let b = b.const_cast();
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__concat(
            __return.clone(),
            (a).clone(),
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (a ).clone() , )
            }),
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((b ).clone()) , )
            }),
            b.with(|__s| __s.size_),
        )
    });
    return;
}
pub fn operator_add_93(
    __return: Ptr<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: u32,
) {
    let a = a.const_cast();
    let b: Value<u32> = Rc::new(RefCell::new(b));
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__concat(
            __return.clone(),
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((a ).clone()) , )
            }),
            a.with(|__s| __s.size_),
            (b.as_pointer()),
            1_usize,
        )
    });
    return;
}
pub fn operator_add_94(
    __return: Ptr<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    a: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    mut b: Ptr<u32>,
) {
    let a = a.as_pointer();
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(__return.clone(), RvalueRef::bind((( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_57 ( LvalueRef::bind((a ).clone()) , (b ).clone() , ) } ) ).as_pointer() )) ;
    return;
}
pub fn operator_eq_95(
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.size_) } == { b.with(|__s| __s.size_) })
        && (({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::compare_147 ( LvalueRef::bind((a ).clone()) , LvalueRef ::bind ( (b ).clone() ) , )
        }) == 0);
}
pub fn operator_ne_96(
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    mut b: Ptr<u32>,
) -> bool {
    let a = a.const_cast();
    return (({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::compare_148(
            LvalueRef::bind((a).clone()),
            b,
        )
    }) != 0);
}
pub fn operator_lt_6(
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::compare_147(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) < 0);
}
pub type anon_97 = usize;
pub const anon_97___local: anon_97 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u32>,
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u32);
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
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_32: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_32, ( { __cpp2rust_copied_25 ( __tmp_32.as_pointer() , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = other.as_pointer();
        field!(this, data_).write(other.with(|__s| __s.data_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, capacity_).write(other.with(|__s| __s.capacity_));
        field!(this, empty_).write(0_u32);
        field!(this, allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
            }
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__release ( LvalueRef::bind((other ).clone()) , )
        });
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<u32>,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        mut n: usize,
        mut c: u32,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this.clone()));
            }
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60 ( LvalueRef::bind(this.clone()) , n , c , )
        });
    }
    pub fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_75 ( LvalueRef::bind(this.clone()) , chars , ) } ) ).as_pointer() ) ;
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<u32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<u32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((this.with(|__s| __s.size_)) as isize);
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) ;
    }
    pub fn rbegin_28(this: LvalueRef<Self>) -> std_reverse_iterator_char32_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_char32_t_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_char32_t_ptr_::constructor_2(
                __v.as_pointer(),
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_26 ( LvalueRef::bind(this.clone()) , )
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend_30(this: LvalueRef<Self>) -> std_reverse_iterator_char32_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_char32_t_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_char32_t_ptr_::constructor_2(
                __v.as_pointer(),
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<u32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_97___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_97___local as usize)
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.size_) == 0_usize);
    }
    pub fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: u32) {
        let this = this.as_pointer();
        if (n > this.with(|__s| __s.size_)) {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60 ( LvalueRef::bind(this.clone()) , ( n ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) , c , )
            });
        } else {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , n , )
            });
        }
    }
    pub fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::resize_41 ( LvalueRef::bind(this.clone()) , n , 0_u32 , )
        });
    }
    pub fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if (n > this.with(|__s| __s.capacity_)) {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(this.clone()) , n , )
            });
        }
    }
    pub fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , 0_usize , )
        });
    }
    pub fn at_50(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<u32> {
        let this = this.as_pointer();
        if (pos >= this.with(|__s| __s.size_)) {
            ({
                throwing___throw_out_of_range_76(Ptr::<i8>::from_string_literal(
                    b"basic_string::at",
                ))
            });
        }
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((pos) as isize));
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<u32> = ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) , (chars ).clone() , n , )
            });
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            });
        } else {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) , (chars ).clone() , n , )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_57(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , ) } ) , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(
                        this.with(|__s| __s.data_.clone()),
                        (this.with(|__s| __s.size_)).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if (n != 0_usize) {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_65(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
    }
    pub fn operator_add_assign_66(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_57 ( LvalueRef::bind(this.clone()) , chars , ) } ) ).as_pointer() ) ;
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u32) {
        let this = this.as_pointer();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
        });
    }
    pub fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(if (this == (other)) {
            (this).clone()
        } else {
            ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_74 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() )
        });
    }
    pub fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            if ({
                __cpp2rust_takes_memory_37(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
                });
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__release ( LvalueRef::bind(this.clone()) , )
                });
                ({
                    __cpp2rust_move_allocator_43(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , )
                });
            } else {
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_74 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
                });
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::clear ( LvalueRef::bind((other ).clone()) , )
                });
            }
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , this .with(|__s| __s . size_ ) , chars , n , ) } ) ).as_pointer() ) ;
    }
    pub fn assign_75(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_74 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: Ptr<u32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        });
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::replace_96 ( LvalueRef::bind(this.clone()) , pos , 0_usize , chars , n , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_82 ( LvalueRef::bind(this.clone()) , pos , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_85(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        mut other_pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
                LvalueRef::bind((other).clone()),
                other_pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        });
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_82 ( LvalueRef::bind(this.clone()) , pos , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) . offset ( ( other_pos ) as isize ) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__limit ( LvalueRef::bind((other ).clone()) , other_pos , n , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_34: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_33: Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { temporary!(__tmp_33, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_11(__tmp_33.as_pointer(), n , c , LvalueRef::bind(temporary!(__tmp_34 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_84 ( LvalueRef::bind(this.clone()) , pos , LvalueRef ::bind ( __tmp_33.as_pointer() ) , ) } ) ).as_pointer()
        });
    }
    pub fn insert_88(
        this: LvalueRef<Self>,
        mut position: Ptr<u32>,
        mut n: usize,
        mut c: u32,
    ) -> Ptr<u32> {
        let this = this.as_pointer();
        let mut pos: usize = ((((position).clone()
            - ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
            })) as i64) as usize);
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_86 ( LvalueRef::bind(this.clone()) , pos , n , c , )
        });
        return ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) ;
    }
    pub fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        });
        n = ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        });
        if (n != 0_usize) {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( pos ) as isize ) , this .with(|__s| __s . data_ .clone()) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
            });
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn erase_95(this: LvalueRef<Self>, mut first: Ptr<u32>, mut last: Ptr<u32>) -> Ptr<u32> {
        let this = this.as_pointer();
        let mut pos: usize = ((((first).clone()
            - ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
            })) as i64) as usize);
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::erase_93(
                LvalueRef::bind(this.clone()),
                pos,
                ((((last).clone() - (first).clone()) as i64) as usize),
            )
        });
        return ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) ;
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<u32>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        });
        n = ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        });
        if (chars_n == 0_usize) {
            return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::erase_93 ( LvalueRef::bind(this.clone()) , pos , n , ) } ) ).as_pointer() ) ;
        }
        let mut size: usize = ((this.with(|__s| __s.size_)).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size > this.with(|__s| __s.capacity_)) {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            })
        } else {
            this.with(|__s| __s.capacity_)
        };
        let mut replaced: Ptr<u32> = ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (replaced).clone(),
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_114 ( LvalueRef::bind(this.clone()) , )
                }),
                pos,
            )
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , size , )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_97(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<u32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::replace_96 ( LvalueRef::bind(this.clone()) , pos , n , (chars ).clone() , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(old, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(RvalueRef::bind((other ).clone() )));
        assign!(other = RvalueRef(*this));
        assign!(*this = RvalueRef(old));
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<u32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        'loop_: while (pos <= this.with(|__s| __s.size_))
            && (n <= (this.with(|__s| __s.size_)).wrapping_sub(pos))
        {
            'for_body: {
                if ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__has_at ( LvalueRef::bind(this.clone()) , pos , (chars ).clone() , n , )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub fn rfind_117(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        if (n > this.with(|__s| __s.size_)) {
            return (18446744073709551615 as usize);
        }
        pos = if (pos < (this.with(|__s| __s.size_)).wrapping_sub(n)) {
            pos
        } else {
            (this.with(|__s| __s.size_)).wrapping_sub(n)
        };
        'loop_: while true {
            'for_body: {
                if ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__has_at ( LvalueRef::bind(this.clone()) , pos , (chars ).clone() , n , )
                }) {
                    return pos;
                }
                if (pos == 0_usize) {
                    return (18446744073709551615 as usize);
                }
            }
            pos.prefix_dec();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn find_first_of_118(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__find_first ( LvalueRef::bind(this.clone()) , chars , pos , n , true , )
        });
    }
    pub fn find_first_not_of_119(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__find_first ( LvalueRef::bind(this.clone()) , chars , pos , n , false , )
        });
    }
    pub fn find_last_of_120(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__find_last ( LvalueRef::bind(this.clone()) , chars , pos , n , true , )
        });
    }
    pub fn find_last_not_of_121(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__find_last ( LvalueRef::bind(this.clone()) , chars , pos , n , false , )
        });
    }
    pub fn find_123(this: LvalueRef<Const<Self>>, mut chars: Ptr<u32>, mut pos: usize) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_116(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                pos,
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , )
                }),
            )
        });
    }
    pub fn find_124(this: LvalueRef<Const<Self>>, c: u32, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<u32> = Rc::new(RefCell::new(c));
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_116(
                LvalueRef::bind(this.clone()),
                (c.as_pointer()),
                pos,
                1_usize,
            )
        });
    }
    pub fn rfind_126(this: LvalueRef<Const<Self>>, mut chars: Ptr<u32>, mut pos: usize) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::rfind_117 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_first_of_129(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_first_of_118 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_first_not_of_132(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_first_not_of_119 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_last_of_135(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_last_of_120 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn find_last_not_of_138(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_last_not_of_121 ( LvalueRef::bind(this.clone()) , (chars ).clone() , pos , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
        mut pos: usize,
        mut n: usize,
    ) {
        let this = this.const_cast();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::substr"),
            )
        });
        {
            temporary!(__tmp_35: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_9(__return.clone(), ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__limit ( LvalueRef::bind(this.clone()) , pos , n , ) } ) , LvalueRef::bind(temporary!(__tmp_35 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__compare ( ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) , this .with(|__s| __s . size_ ) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
        });
    }
    pub fn compare_148(this: LvalueRef<Const<Self>>, mut chars: Ptr<u32>) -> i32 {
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__compare ( ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) , this .with(|__s| __s . size_ ) , (chars ).clone() , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn compare_149(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<u32>,
        mut chars_n: usize,
    ) -> i32 {
        let this = this.const_cast();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::compare"),
            )
        });
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__compare ( ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__limit ( LvalueRef::bind(this.clone()) , pos , n , ) } ) , chars , chars_n , )
        });
    }
    pub fn compare_150(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<u32>,
    ) -> i32 {
        let this = this.const_cast();
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::compare_149 ( LvalueRef::bind(this.clone()) , pos , n , (chars ).clone() , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    fn __length(mut chars: Ptr<u32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_36: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_36 = Rc::new(RefCell::new(0_u32)));
                char_traits_eq_98(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_36.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<u32>, mut from: Ptr<u32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    fn __compare(mut a: Ptr<u32>, mut a_n: usize, mut b: Ptr<u32>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if ({
                        char_traits_lt_99(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_99(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (a_n < b_n) {
            -1_i32
        } else {
            if (a_n > b_n) { 1 } else { 0 }
        };
    }
    fn __concat(
        __return: Ptr<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
        mut a: Ptr<u32>,
        mut a_n: usize,
        mut b: Ptr<u32>,
        mut b_n: usize,
    ) {
        object!(string, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::reserve_44 ( LvalueRef::bind(string .as_pointer() ) , ( a_n ) . wrapping_add ( b_n ) , )
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(string .as_pointer() ) , (a ).clone() , a_n , )
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(string .as_pointer() ) , (b ).clone() , b_n , )
        });
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(__return.clone(), RvalueRef::bind(string .as_pointer() )) ;
        return;
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<u32> {
        let this = this.as_pointer();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if (pos > this.with(|__s| __s.size_)) {
            ({ throwing___throw_out_of_range_76((what).clone()) });
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if (n < (this.with(|__s| __s.size_)).wrapping_sub(pos)) {
            n
        } else {
            (this.with(|__s| __s.size_)).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_u32);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u32)
                    .collect::<Box<[u32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            __cpp2rust_same_allocator_31(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            field!(this, data_).write(other.with(|__s| __s.data_.clone()));
            field!(this, size_).write(other.with(|__s| __s.size_));
            field!(this, capacity_).write(other.with(|__s| __s.capacity_));
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__release ( LvalueRef::bind((other ).clone()) , )
            });
        } else {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_114 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , )
            });
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::clear ( LvalueRef::bind((other ).clone()) , )
            });
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if (n
            > ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size ( LvalueRef::bind(this.clone()) , )
            }))
        {
            ({
                throwing___throw_length_error_79(Ptr::<i8>::from_string_literal(
                    b"basic_string::_M_create",
                ))
            });
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_97___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        });
        let mut grown: Ptr<u32> = ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (grown).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u32> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u32> = ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (moved).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: Ptr<u32>,
        mut n: usize,
    ) -> bool {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    if !({
                        char_traits_eq_98(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone())
                                    .offset(((pos).wrapping_add(i)) as isize),
                            ),
                            LvalueRef::bind(chars.offset((i) as isize)),
                        )
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    fn __has(mut chars: Ptr<u32>, mut n: usize, c: u32) -> bool {
        let c: Value<u32> = Rc::new(RefCell::new(c));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    if ({
                        char_traits_eq_98(
                            LvalueRef::bind(chars.offset((i) as isize)),
                            LvalueRef::bind(c.as_pointer()),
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
    fn __find_first(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = this.const_cast();
        'loop_: while (pos < this.with(|__s| __s.size_)) {
            'for_body: {
                if ({
                    (({
                        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__has ( (chars ).clone() , n , ( elem!(this .with(|__s| __s . data_ .clone()) , pos ) .read() ) , )
                    }) as i32)
                } == { (in_ as i32) })
                {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    fn __find_last(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = this.const_cast();
        {
            let mut i: usize = if (pos < this.with(|__s| __s.size_)) {
                (pos).wrapping_add(1_usize)
            } else {
                this.with(|__s| __s.size_)
            };
            'loop_: while (i > 0_usize) {
                'for_body: {
                    if ({
                        (({
                            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__has ( (chars ).clone() , n , ( elem!(this .with(|__s| __s . data_ .clone()) , ( i ) . wrapping_sub ( 1_usize ) ) .read() ) , )
                        }) as i32)
                    } == { (in_ as i32) })
                    {
                        return (i).wrapping_sub(1_usize);
                    }
                }
                i.prefix_dec();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub fn append_61_class_std_reverse_iterator_char32_t_ptr__void(
        this: LvalueRef<Self>,
        first: std_reverse_iterator_char32_t_ptr_,
        last: std_reverse_iterator_char32_t_ptr_,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let first: Value<std_reverse_iterator_char32_t_ptr_> = Rc::new(RefCell::new(first));
        let last: Value<std_reverse_iterator_char32_t_ptr_> = Rc::new(RefCell::new(last));
        object!(chars, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        'loop_: while ({
            operator_ne_2(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            'for_body: {
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) , ((( { std_reverse_iterator_char32_t_ptr_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).as_pointer().read()) , )
                });
            }
            std_reverse_iterator_char32_t_ptr_::operator_inc_8(LvalueRef::bind(first.as_pointer()));
        }
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) } ) ).as_pointer() ) ;
    }
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            if ({
                __cpp2rust_replaces_allocator_49(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
                });
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__release ( LvalueRef::bind(this.clone()) , )
                });
            }
            ({
                __cpp2rust_copy_allocator_52(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_73 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (other ).clone() ) , ) } ) ).as_pointer() ) ;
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
impl Upcast<std_logic_error> for std_length_error {
    fn upcast(__p: Ptr<std_length_error>) -> Ptr<std_logic_error> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_length_error> for std_logic_error {
    fn downcast(__p: Ptr<std_logic_error>) -> Ptr<std_length_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base))
        })
    }
}
impl Upcast<std_exception> for std_length_error {
    fn upcast(__p: Ptr<std_length_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std_length_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_length_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_logic_error>(offset_of_field!(std_logic_error, __base))
                .derived_ptr::<std_length_error>(offset_of_field!(std_length_error, __base))
        })
    }
}
impl Polymorphic for std_length_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_length_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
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
            .write(VPtr::new(&std_length_error::__VTABLE_0));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_length_error>) {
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
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4((field_ptr!(this, value)).with(|__p| __p.0.as_pointer()), RvalueRef::bind((key ).clone() )) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: (
        Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        Value<i32>,
    ),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ {  fn upcast(__p: Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > ) -> Ptr< std___cpp2rust_hash_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__> for std___cpp2rust_hash_link {  fn downcast(__p: Ptr< std___cpp2rust_hash_link > ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); field!(this, code).write(_a0.with(|__s| __s . code ) ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
 } }); } }
pub fn __cpp2rust_next_bucket_count_100(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_101.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_102.with(|rc| rc.borrow()[__idx0])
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
            primes_102.with(|rc| rc.borrow()[__idx0])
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >>; type IteratorCategory = ForwardIteratorTag ; }
pub fn operator_ne_103(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_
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
    hash_: std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___,
    #[offset(49)]
    #[byte_size(1)]
    equal_:
        std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        Value<i32>,
    )>,
}
impl std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_26 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
 } }); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__count_81_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_37: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_37 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_103 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_37.as_pointer() ) , ) } ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_69_struct_std_pair_const_class_std_basic_string_wchar_t___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_100 ( n , ) } ) ;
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
} ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__find_82_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_69_struct_std_pair_const_class_std_basic_string_wchar_t___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_69_struct_std___cpp2rust_mapped_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_69_struct_std_pair_const_class_std_basic_string_wchar_t___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_69_struct_std_pair_const_class_std_basic_string_wchar_t___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __count_81_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__find_82_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( { std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { count . prefix_inc () ;
link = link .with(|__s| __s . next .clone()) ;
} return count ;
} fn __find_82_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_53 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_38 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_44 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
libcc2rs::shared_static!(
    static small_101: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
libcc2rs::shared_static!(
    static primes_102: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_> for std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ {  fn upcast(__p: Ptr< std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ > ) -> Ptr< std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___> for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ > ) -> Ptr< std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___>(offset_of_field!(std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___, __base))) } }
impl std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_38: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_39: Value<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_40: Value<CxxAllocator<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_38 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_40 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = ( { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__find_82_class_std_basic_string_wchar_t_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_41: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node = ( { temporary!(__tmp_41 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_69_struct_std___cpp2rust_mapped_class_std_basic_string_wchar_t_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_41.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) } ;
( { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
 } }); } }
pub fn show_104(
    s: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let s = s.const_cast();
    printf!(
        b"%zu:",
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind((s).clone()),
            )
        })
    );
    {
        let __begin0: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind((s ).clone()) , )
            }),
        ));
        let __end0: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27(
                    LvalueRef::bind((s).clone()),
                )
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i32 = ((*__begin0.borrow()).read());
            printf!(b" %x", (c as u32));
        }
    }
    printf!(
        b" [%u]\n",
        ((elem!(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::c_str(
                    LvalueRef::bind((s).clone()),
                )
            }),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                    LvalueRef::bind((s).clone()),
                )
            })
        )
        .read()) as u32)
    );
}
pub fn show_105(s: LvalueRef<Const<Vec<i8>>>) {
    let s = s.const_cast();
    printf!(b"%zu:", ((*s.upgrade().deref()).len() - 1));
    {
        let __begin0: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay()))));
        let __end0: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((s.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i8 =
                ((Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read());
            printf!(b" %x", (c as u32));
        }
    }
    printf!(
        b" [%u]\n",
        ((elem!((s.decay()), { ((*s.upgrade().deref()).len() - 1) }).read()) as u32)
    );
}
pub fn show_106(
    s: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) {
    let s = s.const_cast();
    printf!(
        b"%zu:",
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::size(
                LvalueRef::bind((s).clone()),
            )
        })
    );
    {
        let __begin0: Value<Ptr<u16>> = Rc::new(RefCell::new(
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_25 ( LvalueRef::bind((s ).clone()) , )
            }),
        ));
        let __end0: Value<Ptr<u16>> = Rc::new(RefCell::new(
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_27 ( LvalueRef::bind((s ).clone()) , )
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: u16 = ((*__begin0.borrow()).read());
            printf!(b" %x", (c as u32));
        }
    }
    printf!( b" [%u]\n" , ( ( elem!(( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::c_str ( LvalueRef::bind((s ).clone()) , ) } ) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::size ( LvalueRef::bind((s ).clone()) , ) } ) ) .read() ) as u32 ) );
}
pub fn show_107(
    s: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) {
    let s = s.const_cast();
    printf!(
        b"%zu:",
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::size(
                LvalueRef::bind((s).clone()),
            )
        })
    );
    {
        let __begin0: Value<Ptr<u32>> = Rc::new(RefCell::new(
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_25 ( LvalueRef::bind((s ).clone()) , )
            }),
        ));
        let __end0: Value<Ptr<u32>> = Rc::new(RefCell::new(
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_27 ( LvalueRef::bind((s ).clone()) , )
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: u32 = ((*__begin0.borrow()).read());
            printf!(b" %x", c);
        }
    }
    printf!( b" [%u]\n" , ( elem!(( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::c_str ( LvalueRef::bind((s ).clone()) , ) } ) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::size ( LvalueRef::bind((s ).clone()) , ) } ) ) .read() ) );
}
pub fn test_108(mut abc: Ptr<i32>, mut cd: Ptr<i32>) {
    object!(
        a,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |a| {
            temporary!(__tmp_42: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(a.clone(), (abc ).clone() , LvalueRef::bind(temporary!(__tmp_42 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    object!(
        e,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        )
    );
    ({ show_104(LvalueRef::bind(a.as_pointer())) });
    ({ show_104(LvalueRef::bind(e.as_pointer())) });
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_66 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , ) ;
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_65 ( LvalueRef::bind(a .as_pointer() ) , LvalueRef ::bind ( a .as_pointer() ) , ) ;
    ({ show_104(LvalueRef::bind(a.as_pointer())) });
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(a.as_pointer()),
            3_usize,
            (elem!(abc, 0).read()),
        )
    });
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
            LvalueRef::bind(a.as_pointer()),
            (elem!(cd, 1).read()),
        )
    });
    ({ show_104(LvalueRef::bind(a.as_pointer())) });
    printf!(
        b"%zu %zu %zu %d\n",
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_123(
                LvalueRef::bind(a.as_pointer()),
                (cd).clone(),
                0_usize,
            )
        }),
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rfind_126(
                LvalueRef::bind(a.as_pointer()),
                (cd).clone(),
                (18446744073709551615 as usize),
            )
        }),
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_124(
                LvalueRef::bind(a.as_pointer()),
                (elem!(abc, 2).read()),
                0_usize,
            )
        }),
        (({
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_123 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , 9_usize , )
            })
        } == { (18446744073709551615 as usize) }) as i32)
    );
    printf!(
        b"%zu %zu %zu %zu\n",
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_first_of_129 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , 0_usize , )
        }),
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_last_of_135 ( LvalueRef::bind(a .as_pointer() ) , (abc ).clone() , (18446744073709551615 as usize ) , )
        }),
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_first_not_of_132 ( LvalueRef::bind(a .as_pointer() ) , (abc ).clone() , 0_usize , )
        }),
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_last_not_of_138 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , (18446744073709551615 as usize ) , )
        })
    );
    object!(
        b,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |b| ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::substr(
                LvalueRef::bind(a.as_pointer()),
                b.clone(),
                2_usize,
                4_usize,
            )
        })
    );
    ({ show_104(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_85(
            LvalueRef::bind(b.as_pointer()),
            1_usize,
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            2_usize,
        )
    });
    ({ show_104(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_93(
            LvalueRef::bind(b.as_pointer()),
            0_usize,
            1_usize,
        )
    });
    ({ show_104(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_97(
            LvalueRef::bind(b.as_pointer()),
            1_usize,
            2_usize,
            (abc).clone(),
        )
    });
    ({ show_104(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_88(
            LvalueRef::bind(b.as_pointer()),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(b .as_pointer() ) , )
            }),
            2_usize,
            (elem!(cd, 0).read()),
        )
    });
    ({ show_104(LvalueRef::bind(b.as_pointer())) });
    printf!(
        b"%d %d %d %d\n",
        (({
            operator_eq_3(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32),
        (({
            operator_lt_4(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32),
        (({
            operator_lt_4(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }) as i32),
        (({ operator_ne_73(LvalueRef::bind(a.as_pointer()), (abc).clone(),) }) as i32)
    );
    {
        temporary!(__tmp_43: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_43,
                operator_add_69(
                    __tmp_43.as_pointer(),
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            );
            show_104(LvalueRef::bind(__tmp_43.as_pointer()))
        })
    };
    {
        temporary!(__tmp_44: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_44,
                operator_add_70(
                    __tmp_44.as_pointer(),
                    (abc).clone(),
                    LvalueRef::bind(b.as_pointer()),
                )
            );
            show_104(LvalueRef::bind(__tmp_44.as_pointer()))
        })
    };
    {
        temporary!(__tmp_45: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_45,
                operator_add_71(
                    __tmp_45.as_pointer(),
                    LvalueRef::bind(b.as_pointer()),
                    (elem!(cd, 0).read()),
                )
            );
            show_104(LvalueRef::bind(__tmp_45.as_pointer()))
        })
    };
    {
        temporary!(__tmp_46: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_46,
                operator_add_72(
                    __tmp_46.as_pointer(),
                    RvalueRef::bind(b.as_pointer()),
                    (cd).clone(),
                )
            );
            show_104(LvalueRef::bind(__tmp_46.as_pointer()))
        })
    };
    object!(
        m,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            RvalueRef::bind(a.as_pointer())
        )
    );
    ({ show_104(LvalueRef::bind(m.as_pointer())) });
    ({ show_104(LvalueRef::bind(a.as_pointer())) });
    assign!(a = m);
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::operator_assign_19(
        LvalueRef::bind(m.as_pointer()),
        (abc).clone(),
    );
    swap(
        (a.as_pointer()).bind_lvalue(),
        (m.as_pointer()).bind_lvalue(),
    );
    ({ show_104(LvalueRef::bind(a.as_pointer())) });
    ({ show_104(LvalueRef::bind(m.as_pointer())) });
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
            LvalueRef::bind(m.as_pointer()),
            3_usize,
        )
    });
    ({ show_104(LvalueRef::bind(m.as_pointer())) });
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
            LvalueRef::bind(m.as_pointer()),
            5_usize,
            (elem!(cd, 1).read()),
        )
    });
    ({ show_104(LvalueRef::bind(m.as_pointer())) });
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear(
            LvalueRef::bind(m.as_pointer()),
        )
    });
    ({ show_104(LvalueRef::bind(m.as_pointer())) });
    printf!(
        b"%d\n",
        (({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::empty(
                LvalueRef::bind(m.as_pointer()),
            )
        }) as i32)
    );
    {
        temporary!(__tmp_47: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<Ptr< i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_47 = Rc::new(RefCell::new(( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(a .as_pointer() ) , ) } ) )))).bind_parameter_object();
            let __last = (temporary!(__tmp_48 = Rc::new(RefCell::new(( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26 ( LvalueRef::bind(a .as_pointer() ) , ) } ) )))).bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    ({
        reverse_109(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(a .as_pointer() ) , )
            }),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind(a.as_pointer()),
                )
            }),
        )
    });
    ({ show_104(LvalueRef::bind(a.as_pointer())) });
    {
        temporary!(__tmp_50: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_49, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(__tmp_49.as_pointer(), ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rbegin_28 ( LvalueRef::bind(a .as_pointer() ) , ) } ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rend_30 ( LvalueRef::bind(a .as_pointer() ) , ) } ) , LvalueRef::bind(temporary!(__tmp_50 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
            show_104(LvalueRef::bind(__tmp_49.as_pointer()))
        })
    };
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_95(
            LvalueRef::bind(a.as_pointer()),
            ({
                remove_110(
                    ({
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(a .as_pointer() ) , )
                    }),
                    ({
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26 ( LvalueRef::bind(a .as_pointer() ) , )
                    }),
                    LvalueRef::bind(abc.offset((0) as isize)),
                )
            }),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind(a.as_pointer()),
                )
            }),
        )
    });
    ({ show_104(LvalueRef::bind(a.as_pointer())) });
    object!(k, std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_1());
    {
        temporary!(__tmp_52: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_51, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_51.as_pointer(), (abc ).clone() , LvalueRef::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ :: operator_index_4 ( LvalueRef::bind(k .as_pointer() ) , RvalueRef ::bind ( __tmp_51.as_pointer() ) , ) } ) ).as_pointer() .write( 1 )
    };
    {
        temporary!(__tmp_54: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_53, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_53.as_pointer(), (cd ).clone() , LvalueRef::bind(temporary!(__tmp_54 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ :: operator_index_4 ( LvalueRef::bind(k .as_pointer() ) , RvalueRef ::bind ( __tmp_53.as_pointer() ) , ) } ) ).as_pointer() .write( 2 )
    };
    {
        temporary!(__tmp_56: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_55, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_55.as_pointer(), (abc ).clone() , LvalueRef::bind(temporary!(__tmp_56 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ :: operator_index_4 ( LvalueRef::bind(k .as_pointer() ) , RvalueRef ::bind ( __tmp_55.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| __v. postfix_inc ())
    };
    {
        let __begin0 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::begin_18 ( LvalueRef::bind(field_ptr!(k .as_pointer() , __base) ) , ) } ) )) ;
        let __end0 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::end_21 ( LvalueRef::bind(field_ptr!(k .as_pointer() , __base) ) , ) } ) )) ;
        'loop_: while ({
            operator_ne_62(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                let p : Ptr< (Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , ) } ) ).as_pointer() ;
                printf!(b"%d ", (*(*p.upgrade().deref()).1.borrow()));
                ({ show_104(LvalueRef::bind({ (*p.upgrade().deref()).0.as_pointer() })) });
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
        }
    }
    printf!(
        b"%d\n",
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_150(
                LvalueRef::bind(a.as_pointer()),
                1_usize,
                1_usize,
                (cd).clone(),
            )
        })
    );
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::at_50(
                LvalueRef::bind(a.as_pointer()),
                99_usize,
            )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let x: Ptr<std_exception> = (__thrown).clone();
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"range")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => 0,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || {
        {
            temporary!(__tmp_57: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_57,
                    ({
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::substr ( LvalueRef::bind(a .as_pointer() ) , __tmp_57.as_pointer() , 99_usize , (18446744073709551615 as usize ) , )
                    })
                );
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                let x: Ptr<std_out_of_range> = (__thrown).clone();
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"range")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => 0,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn test_111(mut abc: Ptr<u16>, mut cd: Ptr<u16>) {
    object!(
        a,
        (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__),
        |a| {
            temporary!(__tmp_58: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(a.clone(), (abc ).clone() , LvalueRef::bind(temporary!(__tmp_58 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    object!(e, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1());
    ({ show_106(LvalueRef::bind(a.as_pointer())) });
    ({ show_106(LvalueRef::bind(e.as_pointer())) });
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ :: operator_add_assign_66 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , ) ;
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ :: operator_add_assign_65 ( LvalueRef::bind(a .as_pointer() ) , LvalueRef ::bind ( a .as_pointer() ) , ) ;
    ({ show_106(LvalueRef::bind(a.as_pointer())) });
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60(
            LvalueRef::bind(a.as_pointer()),
            3_usize,
            (elem!(abc, 0).read()),
        )
    });
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back(
            LvalueRef::bind(a.as_pointer()),
            (elem!(cd, 1).read()),
        )
    });
    ({ show_106(LvalueRef::bind(a.as_pointer())) });
    printf!(
        b"%zu %zu %zu %d\n",
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_123(
                LvalueRef::bind(a.as_pointer()),
                (cd).clone(),
                0_usize,
            )
        }),
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::rfind_126 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , (18446744073709551615 as usize ) , )
        }),
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_124(
                LvalueRef::bind(a.as_pointer()),
                (elem!(abc, 2).read()),
                0_usize,
            )
        }),
        (({
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_123 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , 9_usize , )
            })
        } == { (18446744073709551615 as usize) }) as i32)
    );
    printf!(
        b"%zu %zu %zu %zu\n",
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_first_of_129 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , 0_usize , )
        }),
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_last_of_135 ( LvalueRef::bind(a .as_pointer() ) , (abc ).clone() , (18446744073709551615 as usize ) , )
        }),
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_first_not_of_132 ( LvalueRef::bind(a .as_pointer() ) , (abc ).clone() , 0_usize , )
        }),
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_last_not_of_138 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , (18446744073709551615 as usize ) , )
        })
    );
    object!(
        b,
        (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__),
        |b| ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::substr(
                LvalueRef::bind(a.as_pointer()),
                b.clone(),
                2_usize,
                4_usize,
            )
        })
    );
    ({ show_106(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_85(
            LvalueRef::bind(b.as_pointer()),
            1_usize,
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            2_usize,
        )
    });
    ({ show_106(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::erase_93(
            LvalueRef::bind(b.as_pointer()),
            0_usize,
            1_usize,
        )
    });
    ({ show_106(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::replace_97(
            LvalueRef::bind(b.as_pointer()),
            1_usize,
            2_usize,
            (abc).clone(),
        )
    });
    ({ show_106(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_88(
            LvalueRef::bind(b.as_pointer()),
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(b .as_pointer() ) , )
            }),
            2_usize,
            (elem!(cd, 0).read()),
        )
    });
    ({ show_106(LvalueRef::bind(b.as_pointer())) });
    printf!(
        b"%d %d %d %d\n",
        (({
            operator_eq_85(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32),
        (({
            operator_lt_5(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32),
        (({
            operator_lt_5(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }) as i32),
        (({ operator_ne_86(LvalueRef::bind(a.as_pointer()), (abc).clone(),) }) as i32)
    );
    {
        temporary!(__tmp_59: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_59,
                operator_add_81(
                    __tmp_59.as_pointer(),
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            );
            show_106(LvalueRef::bind(__tmp_59.as_pointer()))
        })
    };
    {
        temporary!(__tmp_60: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_60,
                operator_add_82(
                    __tmp_60.as_pointer(),
                    (abc).clone(),
                    LvalueRef::bind(b.as_pointer()),
                )
            );
            show_106(LvalueRef::bind(__tmp_60.as_pointer()))
        })
    };
    {
        temporary!(__tmp_61: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_61,
                operator_add_83(
                    __tmp_61.as_pointer(),
                    LvalueRef::bind(b.as_pointer()),
                    (elem!(cd, 0).read()),
                )
            );
            show_106(LvalueRef::bind(__tmp_61.as_pointer()))
        })
    };
    {
        temporary!(__tmp_62: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_62,
                operator_add_84(
                    __tmp_62.as_pointer(),
                    RvalueRef::bind(b.as_pointer()),
                    (cd).clone(),
                )
            );
            show_106(LvalueRef::bind(__tmp_62.as_pointer()))
        })
    };
    object!(m, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(RvalueRef::bind(a .as_pointer() )));
    ({ show_106(LvalueRef::bind(m.as_pointer())) });
    ({ show_106(LvalueRef::bind(a.as_pointer())) });
    assign!(a = m);
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ :: operator_assign_19 ( LvalueRef::bind(m .as_pointer() ) , (abc ).clone() , ) ;
    swap(
        (a.as_pointer()).bind_lvalue(),
        (m.as_pointer()).bind_lvalue(),
    );
    ({ show_106(LvalueRef::bind(a.as_pointer())) });
    ({ show_106(LvalueRef::bind(m.as_pointer())) });
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::resize_42(
            LvalueRef::bind(m.as_pointer()),
            3_usize,
        )
    });
    ({ show_106(LvalueRef::bind(m.as_pointer())) });
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::resize_41(
            LvalueRef::bind(m.as_pointer()),
            5_usize,
            (elem!(cd, 1).read()),
        )
    });
    ({ show_106(LvalueRef::bind(m.as_pointer())) });
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::clear(
            LvalueRef::bind(m.as_pointer()),
        )
    });
    ({ show_106(LvalueRef::bind(m.as_pointer())) });
    printf!(
        b"%d\n",
        (({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::empty(
                LvalueRef::bind(m.as_pointer()),
            )
        }) as i32)
    );
    {
        temporary!(__tmp_63: Value<Ptr< u16 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<Ptr< u16 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_63 = Rc::new(RefCell::new(( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(a .as_pointer() ) , ) } ) )))).bind_parameter_object();
            let __last = (temporary!(__tmp_64 = Rc::new(RefCell::new(( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_26 ( LvalueRef::bind(a .as_pointer() ) , ) } ) )))).bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<u16> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    ({
        reverse_112(
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(a .as_pointer() ) , )
            }),
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_26 ( LvalueRef::bind(a .as_pointer() ) , )
            }),
        )
    });
    ({ show_106(LvalueRef::bind(a.as_pointer())) });
    {
        temporary!(__tmp_66: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_65, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_12_1(__tmp_65.as_pointer(), ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::rbegin_28 ( LvalueRef::bind(a .as_pointer() ) , ) } ) , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::rend_30 ( LvalueRef::bind(a .as_pointer() ) , ) } ) , LvalueRef::bind(temporary!(__tmp_66 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
            show_106(LvalueRef::bind(__tmp_65.as_pointer()))
        })
    };
    ({
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::erase_95(
            LvalueRef::bind(a.as_pointer()),
            ({
                remove_113(
                    ({
                        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(a .as_pointer() ) , )
                    }),
                    ({
                        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_26 ( LvalueRef::bind(a .as_pointer() ) , )
                    }),
                    LvalueRef::bind(abc.offset((0) as isize)),
                )
            }),
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_26 ( LvalueRef::bind(a .as_pointer() ) , )
            }),
        )
    });
    ({ show_106(LvalueRef::bind(a.as_pointer())) });
    object!(k, std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::constructor_1());
    {
        temporary!(__tmp_68: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_67, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(__tmp_67.as_pointer(), (abc ).clone() , LvalueRef::bind(temporary!(__tmp_68 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ :: operator_index_4 ( LvalueRef::bind(k .as_pointer() ) , RvalueRef ::bind ( __tmp_67.as_pointer() ) , ) } ) ).as_pointer() .write( 1 )
    };
    {
        temporary!(__tmp_70: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_69, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(__tmp_69.as_pointer(), (cd ).clone() , LvalueRef::bind(temporary!(__tmp_70 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ :: operator_index_4 ( LvalueRef::bind(k .as_pointer() ) , RvalueRef ::bind ( __tmp_69.as_pointer() ) , ) } ) ).as_pointer() .write( 2 )
    };
    {
        temporary!(__tmp_72: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_71, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(__tmp_71.as_pointer(), (abc ).clone() , LvalueRef::bind(temporary!(__tmp_72 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ :: operator_index_4 ( LvalueRef::bind(k .as_pointer() ) , RvalueRef ::bind ( __tmp_71.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| __v. postfix_inc ())
    };
    {
        let __begin0 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::begin_18 ( LvalueRef::bind(field_ptr!(k .as_pointer() , __base) ) , ) } ) )) ;
        let __end0 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::end_21 ( LvalueRef::bind(field_ptr!(k .as_pointer() , __base) ) , ) } ) )) ;
        'loop_: while ({
            operator_ne_63(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                let p : Ptr< (Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , ) } ) ).as_pointer() ;
                printf!(b"%d ", (*(*p.upgrade().deref()).1.borrow()));
                ({ show_106(LvalueRef::bind({ (*p.upgrade().deref()).0.as_pointer() })) });
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
        }
    }
    printf!(
        b"%d\n",
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_150 ( LvalueRef::bind(a .as_pointer() ) , 1_usize , 1_usize , (cd ).clone() , )
        })
    );
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::at_50(
                LvalueRef::bind(a.as_pointer()),
                99_usize,
            )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let x: Ptr<std_exception> = (__thrown).clone();
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"range")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => 0,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || {
        {
            temporary!(__tmp_73: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_73,
                    ({
                        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::substr ( LvalueRef::bind(a .as_pointer() ) , __tmp_73.as_pointer() , 99_usize , (18446744073709551615 as usize ) , )
                    })
                );
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                let x: Ptr<std_out_of_range> = (__thrown).clone();
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"range")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => 0,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn test_114(mut abc: Ptr<u32>, mut cd: Ptr<u32>) {
    object!(
        a,
        (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__),
        |a| {
            temporary!(__tmp_74: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_10(a.clone(), (abc ).clone() , LvalueRef::bind(temporary!(__tmp_74 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    object!(e, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
    ({ show_107(LvalueRef::bind(a.as_pointer())) });
    ({ show_107(LvalueRef::bind(e.as_pointer())) });
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ :: operator_add_assign_66 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , ) ;
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ :: operator_add_assign_65 ( LvalueRef::bind(a .as_pointer() ) , LvalueRef ::bind ( a .as_pointer() ) , ) ;
    ({ show_107(LvalueRef::bind(a.as_pointer())) });
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60(
            LvalueRef::bind(a.as_pointer()),
            3_usize,
            (elem!(abc, 0).read()),
        )
    });
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back(
            LvalueRef::bind(a.as_pointer()),
            (elem!(cd, 1).read()),
        )
    });
    ({ show_107(LvalueRef::bind(a.as_pointer())) });
    printf!(
        b"%zu %zu %zu %d\n",
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_123(
                LvalueRef::bind(a.as_pointer()),
                (cd).clone(),
                0_usize,
            )
        }),
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::rfind_126 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , (18446744073709551615 as usize ) , )
        }),
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_124(
                LvalueRef::bind(a.as_pointer()),
                (elem!(abc, 2).read()),
                0_usize,
            )
        }),
        (({
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_123 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , 9_usize , )
            })
        } == { (18446744073709551615 as usize) }) as i32)
    );
    printf!(
        b"%zu %zu %zu %zu\n",
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_first_of_129 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , 0_usize , )
        }),
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_last_of_135 ( LvalueRef::bind(a .as_pointer() ) , (abc ).clone() , (18446744073709551615 as usize ) , )
        }),
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_first_not_of_132 ( LvalueRef::bind(a .as_pointer() ) , (abc ).clone() , 0_usize , )
        }),
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_last_not_of_138 ( LvalueRef::bind(a .as_pointer() ) , (cd ).clone() , (18446744073709551615 as usize ) , )
        })
    );
    object!(
        b,
        (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__),
        |b| ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::substr(
                LvalueRef::bind(a.as_pointer()),
                b.clone(),
                2_usize,
                4_usize,
            )
        })
    );
    ({ show_107(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_85(
            LvalueRef::bind(b.as_pointer()),
            1_usize,
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            2_usize,
        )
    });
    ({ show_107(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::erase_93(
            LvalueRef::bind(b.as_pointer()),
            0_usize,
            1_usize,
        )
    });
    ({ show_107(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::replace_97(
            LvalueRef::bind(b.as_pointer()),
            1_usize,
            2_usize,
            (abc).clone(),
        )
    });
    ({ show_107(LvalueRef::bind(b.as_pointer())) });
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_88(
            LvalueRef::bind(b.as_pointer()),
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(b .as_pointer() ) , )
            }),
            2_usize,
            (elem!(cd, 0).read()),
        )
    });
    ({ show_107(LvalueRef::bind(b.as_pointer())) });
    printf!(
        b"%d %d %d %d\n",
        (({
            operator_eq_95(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32),
        (({
            operator_lt_6(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) as i32),
        (({
            operator_lt_6(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }) as i32),
        (({ operator_ne_96(LvalueRef::bind(a.as_pointer()), (abc).clone(),) }) as i32)
    );
    {
        temporary!(__tmp_75: Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_75,
                operator_add_91(
                    __tmp_75.as_pointer(),
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            );
            show_107(LvalueRef::bind(__tmp_75.as_pointer()))
        })
    };
    {
        temporary!(__tmp_76: Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_76,
                operator_add_92(
                    __tmp_76.as_pointer(),
                    (abc).clone(),
                    LvalueRef::bind(b.as_pointer()),
                )
            );
            show_107(LvalueRef::bind(__tmp_76.as_pointer()))
        })
    };
    {
        temporary!(__tmp_77: Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_77,
                operator_add_93(
                    __tmp_77.as_pointer(),
                    LvalueRef::bind(b.as_pointer()),
                    (elem!(cd, 0).read()),
                )
            );
            show_107(LvalueRef::bind(__tmp_77.as_pointer()))
        })
    };
    {
        temporary!(__tmp_78: Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_78,
                operator_add_94(
                    __tmp_78.as_pointer(),
                    RvalueRef::bind(b.as_pointer()),
                    (cd).clone(),
                )
            );
            show_107(LvalueRef::bind(__tmp_78.as_pointer()))
        })
    };
    object!(m, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(RvalueRef::bind(a .as_pointer() )));
    ({ show_107(LvalueRef::bind(m.as_pointer())) });
    ({ show_107(LvalueRef::bind(a.as_pointer())) });
    assign!(a = m);
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ :: operator_assign_19 ( LvalueRef::bind(m .as_pointer() ) , (abc ).clone() , ) ;
    swap(
        (a.as_pointer()).bind_lvalue(),
        (m.as_pointer()).bind_lvalue(),
    );
    ({ show_107(LvalueRef::bind(a.as_pointer())) });
    ({ show_107(LvalueRef::bind(m.as_pointer())) });
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::resize_42(
            LvalueRef::bind(m.as_pointer()),
            3_usize,
        )
    });
    ({ show_107(LvalueRef::bind(m.as_pointer())) });
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::resize_41(
            LvalueRef::bind(m.as_pointer()),
            5_usize,
            (elem!(cd, 1).read()),
        )
    });
    ({ show_107(LvalueRef::bind(m.as_pointer())) });
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::clear(
            LvalueRef::bind(m.as_pointer()),
        )
    });
    ({ show_107(LvalueRef::bind(m.as_pointer())) });
    printf!(
        b"%d\n",
        (({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::empty(
                LvalueRef::bind(m.as_pointer()),
            )
        }) as i32)
    );
    {
        temporary!(__tmp_79: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_80: Value<Ptr< u32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_79 = Rc::new(RefCell::new(( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(a .as_pointer() ) , ) } ) )))).bind_parameter_object();
            let __last = (temporary!(__tmp_80 = Rc::new(RefCell::new(( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_26 ( LvalueRef::bind(a .as_pointer() ) , ) } ) )))).bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<u32> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    ({
        reverse_115(
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(a .as_pointer() ) , )
            }),
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_26 ( LvalueRef::bind(a .as_pointer() ) , )
            }),
        )
    });
    ({ show_107(LvalueRef::bind(a.as_pointer())) });
    {
        temporary!(__tmp_82: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_81, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(__tmp_81.as_pointer(), ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::rbegin_28 ( LvalueRef::bind(a .as_pointer() ) , ) } ) , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::rend_30 ( LvalueRef::bind(a .as_pointer() ) , ) } ) , LvalueRef::bind(temporary!(__tmp_82 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
            show_107(LvalueRef::bind(__tmp_81.as_pointer()))
        })
    };
    ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::erase_95(
            LvalueRef::bind(a.as_pointer()),
            ({
                remove_116(
                    ({
                        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(a .as_pointer() ) , )
                    }),
                    ({
                        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_26 ( LvalueRef::bind(a .as_pointer() ) , )
                    }),
                    LvalueRef::bind(abc.offset((0) as isize)),
                )
            }),
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_26 ( LvalueRef::bind(a .as_pointer() ) , )
            }),
        )
    });
    ({ show_107(LvalueRef::bind(a.as_pointer())) });
    object!(k, std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::constructor_1());
    {
        temporary!(__tmp_84: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_83: Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_83, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_10(__tmp_83.as_pointer(), (abc ).clone() , LvalueRef::bind(temporary!(__tmp_84 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ :: operator_index_4 ( LvalueRef::bind(k .as_pointer() ) , RvalueRef ::bind ( __tmp_83.as_pointer() ) , ) } ) ).as_pointer() .write( 1 )
    };
    {
        temporary!(__tmp_86: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_85: Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_85, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_10(__tmp_85.as_pointer(), (cd ).clone() , LvalueRef::bind(temporary!(__tmp_86 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ :: operator_index_4 ( LvalueRef::bind(k .as_pointer() ) , RvalueRef ::bind ( __tmp_85.as_pointer() ) , ) } ) ).as_pointer() .write( 2 )
    };
    {
        temporary!(__tmp_88: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_87: Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_87, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_10(__tmp_87.as_pointer(), (abc ).clone() , LvalueRef::bind(temporary!(__tmp_88 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ :: operator_index_4 ( LvalueRef::bind(k .as_pointer() ) , RvalueRef ::bind ( __tmp_87.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| __v. postfix_inc ())
    };
    {
        let __begin0 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::begin_18 ( LvalueRef::bind(field_ptr!(k .as_pointer() , __base) ) , ) } ) )) ;
        let __end0 : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::end_21 ( LvalueRef::bind(field_ptr!(k .as_pointer() , __base) ) , ) } ) )) ;
        'loop_: while ({
            operator_ne_64(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                let p : Ptr< (Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) > = (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , ) } ) ).as_pointer() ;
                printf!(b"%d ", (*(*p.upgrade().deref()).1.borrow()));
                ({ show_107(LvalueRef::bind({ (*p.upgrade().deref()).0.as_pointer() })) });
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
        }
    }
    printf!(
        b"%d\n",
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::compare_150 ( LvalueRef::bind(a .as_pointer() ) , 1_usize , 1_usize , (cd ).clone() , )
        })
    );
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::at_50(
                LvalueRef::bind(a.as_pointer()),
                99_usize,
            )
        });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let x: Ptr<std_exception> = (__thrown).clone();
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"range")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => 0,
                        false => -1,
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || {
        {
            temporary!(__tmp_89: Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_89,
                    ({
                        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::substr ( LvalueRef::bind(a .as_pointer() ) , __tmp_89.as_pointer() , 99_usize , (18446744073709551615 as usize ) , )
                    })
                );
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_out_of_range>>("St12out_of_range") {
                let x: Ptr<std_out_of_range> = (__thrown).clone();
                {
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"range")).to_c_u8_bytes();
                    __bytes.push(b'\n');
                    match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                        true => 0,
                        false => -1,
                    }
                };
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
    ({
        test_108(
            Ptr::<i32>::from_string_literal(&[97 as i32, 98 as i32, 99 as i32, 0 as i32]),
            Ptr::<i32>::from_string_literal(&[99 as i32, 100 as i32, 0 as i32]),
        )
    });
    ({
        test_111(
            Ptr::<u16>::from_string_literal(&[97 as u16, 98 as u16, 99 as u16, 0 as u16]),
            Ptr::<u16>::from_string_literal(&[99 as u16, 100 as u16, 0 as u16]),
        )
    });
    ({
        test_114(
            Ptr::<u32>::from_string_literal(&[97 as u32, 98 as u32, 99 as u32, 0 as u32]),
            Ptr::<u32>::from_string_literal(&[99 as u32, 100 as u32, 0 as u32]),
        )
    });
    object!(
        mut v,
        (CxxVector<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>),
        |v| {
            temporary!(__tmp_91: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_92: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_93: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_90: Value<Box<[ std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            CxxVector::construct((v), (((Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_90, { let mut _elements = ::libcc2rs::ElementsGuard::new({ let __first = __tmp_90.as_pointer().decay().offset(0); move |__i| { Destructible::destroy(ReferenceBinding::bind_lvalue(__first.offset(__i))); } }); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_90.as_pointer().decay().offset(0), Ptr::<i32 >::from_string_literal(&[122 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_91 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
_elements.constructed(); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_90.as_pointer().decay().offset(1), Ptr::<i32 >::from_string_literal(&[121 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_92 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
_elements.constructed(); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_90.as_pointer().decay().offset(2), Ptr::<i32 >::from_string_literal(&[120 as i32 , 120 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_93 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
_elements.constructed(); } ).decay() ), 3) ))).as_pointer()).bind_parameter_object(),))
        }
    );
    {
        temporary!(__tmp_94: Value<RandomAccessIterator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_95: Value<RandomAccessIterator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_94 = Rc::new(RefCell::new((v).begin())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_95 = Rc::new(RefCell::new((v).end())))).bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            > {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        let __begin1: Value<
            RandomAccessIterator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        > = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<
            RandomAccessIterator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        > = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let s: Ptr<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            > = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer();
            ({ show_104(LvalueRef::bind((s).clone())) });
        }
    }
    object!(um, std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_1());
    {
        temporary!(__tmp_97: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_96: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_96, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_96.as_pointer(), Ptr::<i32 >::from_string_literal(&[107 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_97 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ :: operator_index_3 ( LvalueRef::bind(um .as_pointer() ) , RvalueRef ::bind ( __tmp_96.as_pointer() ) , ) } ) ).as_pointer() .write( 4 )
    };
    {
        temporary!(__tmp_99: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_101: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_100: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d %zu\n" , ((( { temporary!(__tmp_98, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_98.as_pointer(), Ptr::<i32 >::from_string_literal(&[107 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_99 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ :: operator_index_3 ( LvalueRef::bind(um .as_pointer() ) , RvalueRef ::bind ( __tmp_98.as_pointer() ) , ) } ) ).as_pointer().read()) , ( { temporary!(__tmp_100, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_100.as_pointer(), Ptr::<i32 >::from_string_literal(&[106 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::count ( LvalueRef::bind(field_ptr!(um .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_100.as_pointer() ) , ) } ) )
    };
    object!(
        w,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |w| {
            temporary!(__tmp_103: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_102: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_104: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_13(w.clone(), ParameterObject::bind(temporary!(__tmp_102 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_103 = Rc::new(RefCell::new(Box::<[_]>::from( [ ( 97 as i32 ) , ( 98 as i32 ) , ] ) ))).decay() ), 2) )))) , LvalueRef::bind(temporary!(__tmp_104 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::operator_assign_20(
        LvalueRef::bind(w.as_pointer()),
        (99 as i32),
    );
    {
        temporary!(__tmp_106: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_105: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_105 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_106 =
                            Rc::new(RefCell::new(Box::<[_]>::from(
                                [(100 as i32), (101 as i32),]
                            )))
                    )
                    .decay()),
                    2
                )))
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_assign_21 ( LvalueRef::bind(w .as_pointer() ) , ParameterObject::bind(__tmp_105.as_pointer()) , )
        })
    };
    ({ show_104(LvalueRef::bind(w.as_pointer())) });
    {
        temporary!(__tmp_108: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_107: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_107,
                ({
                    temporary!(__tmp_108 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                    basic_string_construct_117(
                        __tmp_107.as_pointer(),
                        ({
                            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(w .as_pointer() ) , )
                        }),
                        ({
                            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26 ( LvalueRef::bind(w .as_pointer() ) , )
                        }),
                        LvalueRef::bind(__tmp_108.as_pointer()),
                    )
                })
            );
            show_105(LvalueRef::bind(__tmp_107.as_pointer()))
        })
    };
    0
}
pub fn iter_swap_118(mut a: Ptr<i32>, mut b: Ptr<i32>) {
    swap(((a).clone()).bind_lvalue(), ((b).clone()).bind_lvalue());
}
pub fn iter_swap_119(mut a: Ptr<u16>, mut b: Ptr<u16>) {
    swap(((a).clone()).bind_lvalue(), ((b).clone()).bind_lvalue());
}
pub fn iter_swap_120(mut a: Ptr<u32>, mut b: Ptr<u32>) {
    swap(((a).clone()).bind_lvalue(), ((b).clone()).bind_lvalue());
}
pub fn remove_110(
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    value: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let value = value.const_cast();
    'loop_: while ({ (first).clone() } != { (last).clone() })
        && (!({ (first.read()) } == { (value.read()) }))
    {
        first.prefix_inc();
    }
    if ({ (first).clone() } == { (last).clone() }) {
        return first;
    }
    let mut out: Ptr<i32> = (first).clone();
    first.prefix_inc();
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            if !({ (first.read()) } == { (value.read()) }) {
                out.write((first.read()));
                out.prefix_inc();
            }
        }
        first.prefix_inc();
    }
    return out;
}
pub fn remove_113(
    mut first: Ptr<u16>,
    mut last: Ptr<u16>,
    value: LvalueRef<Const<u16>>,
) -> Ptr<u16> {
    let value = value.const_cast();
    'loop_: while ({ (first).clone() } != { (last).clone() })
        && (!({ ((first.read()) as i32) } == { ((value.read()) as i32) }))
    {
        first.prefix_inc();
    }
    if ({ (first).clone() } == { (last).clone() }) {
        return first;
    }
    let mut out: Ptr<u16> = (first).clone();
    first.prefix_inc();
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            if !({ ((first.read()) as i32) } == { ((value.read()) as i32) }) {
                out.write((first.read()));
                out.prefix_inc();
            }
        }
        first.prefix_inc();
    }
    return out;
}
pub fn remove_116(
    mut first: Ptr<u32>,
    mut last: Ptr<u32>,
    value: LvalueRef<Const<u32>>,
) -> Ptr<u32> {
    let value = value.const_cast();
    'loop_: while ({ (first).clone() } != { (last).clone() })
        && (!({ (first.read()) } == { (value.read()) }))
    {
        first.prefix_inc();
    }
    if ({ (first).clone() } == { (last).clone() }) {
        return first;
    }
    let mut out: Ptr<u32> = (first).clone();
    first.prefix_inc();
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            if !({ (first.read()) } == { (value.read()) }) {
                out.write((first.read()));
                out.prefix_inc();
            }
        }
        first.prefix_inc();
    }
    return out;
}
pub fn reverse_109(mut first: Ptr<i32>, mut last: Ptr<i32>) {
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        last.prefix_dec();
        if ({ (first).clone() } == { (last).clone() }) {
            return;
        }
        ({ iter_swap_118((first).clone(), (last).clone()) });
        first.prefix_inc();
    }
}
pub fn reverse_112(mut first: Ptr<u16>, mut last: Ptr<u16>) {
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        last.prefix_dec();
        if ({ (first).clone() } == { (last).clone() }) {
            return;
        }
        ({ iter_swap_119((first).clone(), (last).clone()) });
        first.prefix_inc();
    }
}
pub fn reverse_115(mut first: Ptr<u32>, mut last: Ptr<u32>) {
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        last.prefix_dec();
        if ({ (first).clone() } == { (last).clone() }) {
            return;
        }
        ({ iter_swap_120((first).clone(), (last).clone()) });
        first.prefix_inc();
    }
}
pub fn throwing___throw_length_error_79(mut what: Ptr<i8>) {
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
pub fn throwing___throw_out_of_range_76(mut what: Ptr<i8>) {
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
pub fn basic_string_construct_117(
    __return: Ptr<Vec<i8>>,
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            {
                let mut __tmp_109 = { ((first.read()) as i8) };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_109));
                    (*__b0).push(0)
                })
            };
        }
        first.prefix_inc();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn char_traits_eq_77(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (a.read()) } == { (b.read()) });
}
pub fn char_traits_eq_88(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_eq_98(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (a.read()) } == { (b.read()) });
}
pub fn char_traits_lt_78(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (a.read()) } < { (b.read()) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_89(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ ((a.read()) as i32) } < { ((b.read()) as i32) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_99(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (a.read()) } < { (b.read()) });
    }
    panic!("ub: non-void function does not return a value")
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_lt_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type IndirectionResult = LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type IndirectionResult = LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { type IndirectionResult = LvalueRef<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { type IndirectionResult = LvalueRef<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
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
impl Constructor<(RvalueRef<Const<Self>>,)>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)>
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)>
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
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
impl Constructor<(RvalueRef<Self>,)>
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(__return.clone(), RvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(__return.clone(), RvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = npos_68.with(|_| ());
    let _ = npos_80.with(|_| ());
    let _ = npos_90.with(|_| ());
}
