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
pub struct std_reverse_iterator_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_char16_t_ptr_ {}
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
impl std_reverse_iterator_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<u32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn __random_below_0(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut product : u128 = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
    let mut low: u64 = product as u64;
    if low < range {
        let mut threshold: u64 = ((range).wrapping_neg() as u64).wrapping_rem(range);
        'loop_: while low < threshold {
            product = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
            low = product as u64;
        }
    }
    return (product >> (64 as i32)) as u64;
}
pub fn __random_below_1(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u32,
) -> u32 {
    let g = g.as_pointer();
    let mut product : u64 = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
    let mut low: u32 = product as u32;
    if low < range {
        let mut threshold: u32 = ((range).wrapping_neg() as u32).wrapping_rem(range);
        'loop_: while low < threshold {
            product = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
            low = product as u32;
        }
    }
    return (product >> (32 as i32)) as u32;
}
pub fn __random_up_to_2(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut generated : u64 = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } ) as u64 ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   ) ;
    if generated > range {
        let mut n: u64 = (range).wrapping_add(1_u64);
        {
            return ({ __random_below_0(LvalueRef::bind((g).clone()), n as u64) }) as u64;
        }
        {}
        let mut scale: u64 = (generated).wrapping_div(n);
        let mut end: u64 = (n).wrapping_mul(scale);
        let mut result : u64 = (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   ) ;
        'loop_: while result >= end {
            result = (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if generated < range {
        let mut n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let mut high: u64 = (n).wrapping_mul({
                __random_up_to_2(
                    LvalueRef::bind((g).clone()),
                    (range).wrapping_div(::std::hint::black_box(n)),
                )
            });
            let mut result : u64 = ( high ) . wrapping_add (   (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   )   ) ;
            if (result <= range) && (result >= high) {
                return result;
            }
        }
    }
    return (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   ) ;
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
pub fn __cpp2rust_copied_3(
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
pub fn __cpp2rust_replaces_allocator_4(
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
pub fn __cpp2rust_copy_allocator_5(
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
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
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
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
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
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<u16>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char16_t__std_char_traits_char16_t__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<u16>> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, data_).cloned().offset((pos) as isize));
    }
    fn __length(mut chars: Ptr<u16>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: Value<u16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_0 = Rc::new(RefCell::new(0_u16)));
                char_traits_eq_9(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<u32>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char32_t__std_char_traits_char32_t__::__length((chars).clone())
        });
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    fn __length(mut chars: Ptr<u32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_1: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_1 = Rc::new(RefCell::new(0_u32)));
                char_traits_eq_11(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
        mut first: Ptr<u32>,
        mut last: Ptr<u32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char32_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_3(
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
    pub fn constructor_14_4(
        this: Ptr<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let chars = chars.const_cast();
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (chars ).clone() ) , )
        };
    }
}
thread_local!(
    pub static npos_12: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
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
            temporary!(__tmp_2: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this.clone(), LvalueRef::bind(temporary!(__tmp_2,   { __cpp2rust_copied_3 ( __tmp_2.as_pointer() , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ) ))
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
            temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_3 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_16(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_3.as_pointer()),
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
    pub fn append_61_const_char32_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<u32>,
        mut last: Ptr<u32>,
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
    pub fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let chars = chars.const_cast();
        let view: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(chars.read()));
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(view .as_pointer() ) , ) }   ,   { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(view .as_pointer() ) , ) }   , ) }   ).as_pointer() ) ;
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
                __cpp2rust_replaces_allocator_4(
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
                __cpp2rust_copy_allocator_5(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_72 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ).as_pointer() ) ;
    }
}
thread_local!(
    pub static npos_18: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_19 = usize;
pub const anon_19___local: anon_19 = 7;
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
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind((other ).clone()) , )
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        };
    }
    pub fn to_std_basic_string_view_char16_t__std_char_traits_char16_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char16_t__std_char_traits_char16_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_19___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_19___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<u16> = {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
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
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u16) {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<u16>, mut from: Ptr<u16>, mut n: usize) {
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
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_u16);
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
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_19___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<u16> = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u16> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u16> = {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
thread_local!(
    pub static npos_20: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_21 = usize;
pub const anon_21___local: anon_21 = 3;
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
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u32);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        };
    }
    pub fn to_std_basic_string_view_char32_t__std_char_traits_char32_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char32_t__std_char_traits_char32_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_21___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_21___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<u32> = {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( field!(this , data_).cloned() . offset ( ( field!(this , size_).read() ) as isize ) , (chars ).clone() , n , )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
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
        return LvalueRef ::bind ( (  { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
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
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: u32) {
        let this = this.as_pointer();
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60 ( LvalueRef::bind(this.clone()) , 1_usize , c , )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<u32>, mut from: Ptr<u32>, mut n: usize) {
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
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_u32);
        }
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
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (   n < ( 2_usize ) . wrapping_mul (   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )   ) && (   n > ( anon_21___local as usize )   ) { ( 2_usize ) . wrapping_mul (   { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<u32> = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<u32> = {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , n , )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as u32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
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
                LvalueRef::bind(({ generic_category_23() }).const_cast()),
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
                category_: (({ generic_category_23() }).const_cast()),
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
                LvalueRef::bind(({ system_category_24() }).const_cast()),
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
                category_: (({ system_category_24() }).const_cast()),
            }
        }
    }
}
pub fn make_error_code_25(mut e: std_errc) -> std_error_code {
    return {
        let __v: Value<std_error_code> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_error_code::constructor_2(
            __v.as_pointer(),
            e as i32,
            LvalueRef::bind(({ generic_category_23() }).const_cast()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn operator_eq_26(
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
            temporary!(__tmp_4: Value<std_error_condition > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new({
                        std_error_category::default_error_condition_virtual(
                            LvalueRef::bind(this.clone()),
                            code,
                        )
                    }))
                );
                operator_eq_26(
                    LvalueRef::bind(__tmp_4.as_pointer()),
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
                    LvalueRef::bind(({ generic_category_23() }).const_cast()),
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
pub fn generic_category_23() -> LvalueRef<Const<std_error_category>> {
    let _ = category_27.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_27.with(|v| v.as_pointer()), __base));
}
pub fn system_category_24() -> LvalueRef<Const<std_error_category>> {
    let _ = category_28.with(|_| ());
    return LvalueRef::bind(field_ptr!(category_28.with(|v| v.as_pointer()), __base));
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
            temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(__tmp_5, {
                    std_error_code::message(
                        LvalueRef::bind(code.as_pointer()),
                        __tmp_5.as_pointer(),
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
            temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_runtime_error::constructor_1(
                field_ptr!(this, __base),
                LvalueRef::bind(temporary!(
                    __tmp_6 = Rc::new(RefCell::new({
                        let mut __s = {
                            let mut r = { (*what.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b": "))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        };
                        __s.append_chars(
                            (*temporary!(__tmp_7, {
                                std_error_code::message(
                                    LvalueRef::bind(code.as_pointer()),
                                    __tmp_7.as_pointer(),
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
            temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_system_error::constructor_2(
                this.clone(),
                (code).clone(),
                LvalueRef::bind(temporary!(
                    __tmp_8 = Rc::new(RefCell::new({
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
            temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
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
                    __tmp_9 = Rc::new(RefCell::new({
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
    static category_27: Value<std___cpp2rust_generic_category> = {
        let __static: Value<std___cpp2rust_generic_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_generic_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_generic_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_27.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    static category_28: Value<std___cpp2rust_system_category> = {
        let __static: Value<std___cpp2rust_system_category> = Rc::new(RefCell::new({
            let __v: Value<std___cpp2rust_system_category> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_system_category::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                category_28.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<std_filesystem_filesystem_error___state>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem_filesystem_error___state>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub fn constructor_9(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) {
        let other = other.const_cast();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        {
            std___control_block::acquire(field!(this, block_).cloned())
        };
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_>,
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
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_filesystem_filesystem_error___state> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
}
impl Destructible for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) -> LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_10: Value<std_shared_ptr_const_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::swap ( LvalueRef::bind(temporary!(__tmp_10, std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_9(__tmp_10.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
            }
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_filesystem_filesystem_error___state>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std_filesystem_filesystem_error___state_::__new_block_39_struct_std_filesystem_filesystem_error___state ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std_filesystem_filesystem_error___state_::__share_this_43_struct_std_filesystem_filesystem_error___state ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_filesystem_filesystem_error___state_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem_filesystem_error___state>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn __new_block_39_struct_std_filesystem_filesystem_error___state(
        mut p: Ptr<std_filesystem_filesystem_error___state>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(96usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_filesystem_filesystem_error___state_  as ZeroInitialization>::zero_init()); std___pointer_block_std_filesystem_filesystem_error___state_::constructor_1(__p.clone(), (p ).clone() ) ;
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
    fn __share_42_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_filesystem_filesystem_error___state>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_struct_std_filesystem_filesystem_error___state(
        this: LvalueRef<Self>,
        mut p: Ptr<std_filesystem_filesystem_error___state>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std_filesystem_filesystem_error___state_::__share_42_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_filesystem___cpp2rust_directory>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(  { std_shared_ptr_std_filesystem___cpp2rust_directory_::__new_block_39_class_std_filesystem___cpp2rust_directory ( (p ).clone() , FalseType , ) }   );
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_this_43_class_std_filesystem___cpp2rust_directory ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem___cpp2rust_directory>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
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
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
        let other = other.as_pointer();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(this, block_).write(field!(other, block_).cloned());
        field!(other, pointer_).write(Ptr::<std_filesystem___cpp2rust_directory>::null());
        field!(other, block_).write(Ptr::<std___control_block>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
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
            temporary!(__tmp_11: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_11 = Rc::new(RefCell::new(
                            <std_shared_ptr_std_filesystem___cpp2rust_directory_>::default()
                        ))
                    )),
                    LvalueRef::bind((this).clone()),
                )
            }
        };
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<std_filesystem___cpp2rust_directory> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std_filesystem___cpp2rust_directory> {
        let this = this.const_cast();
        return field!(this, pointer_).cloned();
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
    }
    fn __new_block_39_class_std_filesystem___cpp2rust_directory(
        mut p: Ptr<std_filesystem___cpp2rust_directory>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(80usize > 0_usize, "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_filesystem___cpp2rust_directory_  as ZeroInitialization>::zero_init()); std___pointer_block_std_filesystem___cpp2rust_directory_::constructor_1(__p.clone(), (p ).clone() ) ;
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
    fn __share_42_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_filesystem___cpp2rust_directory>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_43_class_std_filesystem___cpp2rust_directory(
        this: LvalueRef<Self>,
        mut p: Ptr<std_filesystem___cpp2rust_directory>,
    ) {
        let this = this.as_pointer();
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_42_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        };
    }
}
impl Destructible for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std___control_block::release(field!(this, block_).cloned())
        };
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            temporary!(__tmp_12: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_12,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
                            __tmp_12.as_pointer(),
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
impl MoveAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_13: Value<std_shared_ptr_std_filesystem___cpp2rust_directory_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_13,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
                            __tmp_13.as_pointer(),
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
impl Default for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn default() -> Self {
        {
            std_shared_ptr_std_filesystem___cpp2rust_directory_ {
                pointer_: Ptr::<std_filesystem___cpp2rust_directory>::null(),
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
pub struct std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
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
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_char__> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(this, pointer_).cloned());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, pointer_).cloned()).is_null());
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
            temporary!(__tmp_14: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(temporary!(__tmp_14, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(__tmp_14.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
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
            temporary!(__tmp_15: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(temporary!(__tmp_15, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(__tmp_15.as_pointer(), RvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
            }
        };
        return LvalueRef::bind((this).clone());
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
            temporary!(__tmp_16: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(temporary!(__tmp_16, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(__tmp_16.as_pointer(), LvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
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
            temporary!(__tmp_17: Value<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(temporary!(__tmp_17, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(__tmp_17.as_pointer(), RvalueRef::bind((other ).clone() )) )) , LvalueRef ::bind ( (this ).clone() ) , )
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
pub struct std___pointer_block_std_filesystem_filesystem_error___state_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem_filesystem_error___state>,
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem_filesystem_error___state_>(
            c"St15__pointer_blockINSt10filesystem16filesystem_error7__stateEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem_filesystem_error___state_,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___pointer_block_std_filesystem_filesystem_error___state_,
                >()
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem_filesystem_error___state_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem_filesystem_error___state_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_filesystem_filesystem_error___state_::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std_filesystem_filesystem_error___state_>(
                        offset_of_field!(
                            std___pointer_block_std_filesystem_filesystem_error___state_,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_filesystem_filesystem_error___state_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_filesystem_filesystem_error___state>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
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
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem_filesystem_error___state_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_filesystem___cpp2rust_directory_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_filesystem___cpp2rust_directory>,
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
            c"St15__pointer_blockINSt10filesystem20__cpp2rust_directoryEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_,
                        __base
                    ),
                );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                )
            {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                    offset_of_field!(
                        std___pointer_block_std_filesystem___cpp2rust_directory_,
                        __base
                    ),
                );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_filesystem___cpp2rust_directory_::dispose(LvalueRef::bind(
                (__this.as_pointer())
                    .derived_ptr::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                        offset_of_field!(
                            std___pointer_block_std_filesystem___cpp2rust_directory_,
                            __base
                        ),
                    ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_filesystem___cpp2rust_directory_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_filesystem___cpp2rust_directory>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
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
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem___cpp2rust_directory_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        field!(this, pointer_).write(field!(_a0, pointer_).cloned());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {}
pub fn make_shared_29(
    __return: Ptr<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    args_0: RvalueRef<std_filesystem_path>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<i8>>,
) {
    let args_0 = args_0.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<std_filesystem_filesystem_error___state> = {
        let __p = Ptr::alloc(
            <std_filesystem_filesystem_error___state as ZeroInitialization>::zero_init(),
        );
        std_filesystem_filesystem_error___state::constructor_1(
            __p.clone(),
            LvalueRef::bind((args_0).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_30(
    __return: Ptr<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<i8>>,
) {
    let args_0 = args_0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<std_filesystem_filesystem_error___state> = {
        let __p = Ptr::alloc(
            <std_filesystem_filesystem_error___state as ZeroInitialization>::zero_init(),
        );
        std_filesystem_filesystem_error___state::constructor_1(
            __p.clone(),
            LvalueRef::bind((args_0).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn make_shared_31(
    __return: Ptr<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: LvalueRef<Const<std_filesystem_path>>,
    args_2: RvalueRef<Vec<i8>>,
) {
    let args_0 = args_0.const_cast();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    let mut p: Ptr<std_filesystem_filesystem_error___state> = {
        let __p = Ptr::alloc(
            <std_filesystem_filesystem_error___state as ZeroInitialization>::zero_init(),
        );
        std_filesystem_filesystem_error___state::constructor_1(
            __p.clone(),
            LvalueRef::bind((args_0).clone()),
            LvalueRef::bind((args_1).clone()),
            LvalueRef::bind((args_2).clone()),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(
        __return.clone(),
        (p).clone(),
    );
    return;
}
pub fn operator_eq_32(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        { std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind((a).clone())) }
    } == {
        { std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind((b).clone())) }
    };
}
pub fn operator_eq_33(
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
pub fn operator_eq_34(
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
pub fn operator_ne_35(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        { std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind((a).clone())) }
    } != {
        { std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind((b).clone())) }
    };
}
thread_local!(
    pub static num_36: Value<i64> = Rc::new(RefCell::new((1_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_38: Value<i64> = Rc::new(RefCell::new((1000000000 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1__1000000000_ {}
thread_local!(
    pub static num_40: Value<i64> =
        Rc::new(RefCell::new((1000000000_i64 * (1 as i64)) / (1 as i64)));
);
thread_local!(
    pub static den_41: Value<i64> = Rc::new(RefCell::new((1 as i64) / (1 as i64)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ratio_1000000000__1_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(32)]
pub struct std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__
{
    #[offset(0)]
    #[byte_size(24)]
    c: CxxVector<(Value<i32>, Value<i32>)>,
    #[offset(24)]
    #[byte_size(1)]
    comp: FnPtr<Generic>,
}
impl std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__ { pub  fn constructor_2(this: Ptr<Self>, compare: LvalueRef<Const<FnPtr<Generic> >>, ) { let compare = compare.const_cast(); CxxVector::construct( field_ptr!(this, c) , ()) ;
field!(this, comp).write((*compare.upgrade().deref()) .copy_from() ); } pub fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<(Value<i32>, Value<i32>) >> { let this = this.const_cast(); return LvalueRef ::bind (  { ((*this .upgrade().deref()) . c ).front() }  ) ;
} pub  fn constructor_16(this: Ptr<Self>, _a0: RvalueRef<std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__ >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct( field_ptr!(this, c) , ((field_ptr!(_a0 , c) ).bind_rvalue(),)) ;
field!(this, comp).write((*_a0.upgrade().deref()) . comp .move_from() ); } pub fn emplace_19_int_int ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); CxxVector::emplace_back((field_ptr!(this , c) ).bind_lvalue(), (<RvalueRef<i32 >>::bind((args_0 ).clone() ),<RvalueRef<i32 >>::bind((args_1 ).clone() ),)) ;
{ temporary!(__tmp_18: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_19: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_18 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).begin() ))); temporary!(__tmp_19 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).end() ))); push_heap_42 ( ParameterObject::bind(__tmp_18.as_pointer()) , ParameterObject::bind(__tmp_19.as_pointer()) , { (*this .upgrade().deref()) . comp .copy_from()  } , ) }   } ;
} }
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn constructor_4_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.const_cast();
        field!(this, count_).write({ temporary!(__tmp_20: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(  { duration_cast_43 ( LvalueRef ::bind ( (other ).clone() ) , ) }   )))) , ) }   } );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            let __rhs = field!(other, count_).read();
            field!(this, count_).with_mut(|__v| *__v = *__v + __rhs)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        return {
            temporary!(__tmp_21: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_21 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::zero() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn min() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        return {
            temporary!(__tmp_22: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_22 =
                            Rc::new(RefCell::new({ std_chrono_duration_values_long_::min() }))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn constructor_3_1(this: Ptr<Self>, count: LvalueRef<Const<i64>>) {
        let count = count.const_cast();
        field!(this, count_).write((count.read()) as i64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    #[offset(0)]
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, count_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return field!(this , since_epoch_).read() ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, since_epoch_).write(  { std_chrono_duration_long__std_ratio_1__1000000000__::zero ( ) }   ); } pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return field!(this , since_epoch_).read() ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    #[offset(0)]
    #[byte_size(8)]
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub  fn constructor_2(this: Ptr<Self>, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d = d.const_cast(); field!(this, since_epoch_).write(d.read() ); } pub fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this = this.const_cast(); return field!(this , since_epoch_).read() ;
} pub fn min ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { return { temporary!(__tmp_23: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __v: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(  { std_chrono_duration_long__std_ratio_1__1000000000__::min ( ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_duration_values_long_ {}
impl std_chrono_duration_values_long_ {
    pub fn zero() -> i64 {
        return 0_i64;
    }
    pub fn min() -> i64 {
        return -9223372036854775808 as i64;
    }
}
pub fn duration_cast_44(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_24: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_24 = Rc::new(RefCell::new(if (1000000000 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind((d).clone()),
                                )
                            }) as i64
                        } * { (1 as i64) as i64 })
                    } else {
                        if (1 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1000000000 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1 as i64) as i64 })
                            } / { (1000000000 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn duration_cast_43(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.const_cast();
    return {
        temporary!(__tmp_25: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_25 = Rc::new(RefCell::new(if (1 as i64) == 1_i64 {
                        ({
                            ({
                                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                    (d).clone(),
                                ))
                            }) as i64
                        } * { (1000000000 as i64) as i64 })
                    } else {
                        if (1000000000 as i64) == 1_i64 {
                            ({
                                ({
                                    std_chrono_duration_long__std_ratio_1__1__::count(
                                        LvalueRef::bind((d).clone()),
                                    )
                                }) as i64
                            } / { (1 as i64) as i64 })
                        } else {
                            ({
                                ({
                                    ({
                                        std_chrono_duration_long__std_ratio_1__1__::count(
                                            LvalueRef::bind((d).clone()),
                                        )
                                    }) as i64
                                } * { (1000000000 as i64) as i64 })
                            } / { (1 as i64) as i64 })
                        }
                    } as i64))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
pub fn operator_add_45(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_27: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_27, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_27.as_pointer(), LvalueRef::bind((a ).clone() )) )) , )
                            }
                        } + {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_28 = Rc::new(RefCell::new(b.read()))
                                    )),
                                )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_46(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_30: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_29 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_30 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_31, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_31.as_pointer(), LvalueRef::bind((b ).clone() )) )) , )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_47(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_33: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_32 = Rc::new(RefCell::new(
                        {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_33 = Rc::new(RefCell::new(a.read()))
                                    )),
                                )
                            }
                        } - {
                            {
                                std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                    LvalueRef::bind(temporary!(
                                        __tmp_34 = Rc::new(RefCell::new(b.read()))
                                    )),
                                )
                            }
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
pub fn operator_sub_48(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_35: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_35 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_36 = Rc::new(RefCell::new({
                    std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_sub_47(
                LvalueRef::bind(__tmp_35.as_pointer()),
                LvalueRef::bind(__tmp_36.as_pointer()),
            )
        }
    };
}
pub fn __read_clock_49(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let time: Value<libcc2rs::Timespec> = Rc::new(RefCell::new(Default::default()));
    {
        let mut __tmp_37 = { time.as_pointer() };
        match nix::time::clock_gettime(nix::time::ClockId::from_raw(id)) {
            Ok(__ts) => {
                (__tmp_37).with_mut(|__t| {
                    __t.tv_sec = __ts.tv_sec() as i64;
                    __t.tv_nsec = __ts.tv_nsec() as i64;
                });
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    };
    return {
        temporary!(__tmp_38: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_duration_long__std_ratio_1__1000000000__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                __v.as_pointer(),
                LvalueRef::bind(temporary!(
                    __tmp_38 = Rc::new(RefCell::new(
                        (({ (*time.borrow()).tv_sec } as i64) * 1000000000_i64) + {
                            (*time.borrow()).tv_nsec
                        }
                    ))
                )),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}
thread_local!(
    pub static is_steady_50: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_system_clock {}
impl std_chrono_system_clock {
    pub fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_39: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(  { __read_clock_49 ( libc::CLOCK_REALTIME , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
    pub fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t = t.const_cast();
        return {
            temporary!(__tmp_41: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_40: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(temporary!(
                    __tmp_40 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_41 = Rc::new(RefCell::new({
                                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , )
                            }))
                        );
                        duration_cast_44(LvalueRef::bind(__tmp_41.as_pointer()))
                    }))
                )))
            }) as ::libc::time_t
        };
    }    pub fn from_time_t ( t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t: Value<::libc::time_t> = Rc::new(RefCell::new(t));
        return {
            temporary!(__tmp_43: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_42: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_42, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(__tmp_42.as_pointer(), LvalueRef::bind(temporary!(__tmp_43, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_43.as_pointer(), LvalueRef::bind((t .as_pointer() ).reinterpret_cast::<i64 >() )) ) )) ) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
thread_local!(
    pub static is_steady_51: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_chrono_steady_clock {}
impl std_chrono_steady_clock {
    pub fn now ( ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_44: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(  { __read_clock_49 ( libc::CLOCK_MONOTONIC , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
thread_local!(
    pub static is_steady_52: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_filesystem___file_clock {}
impl std_filesystem___file_clock {
    pub fn now ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_45: Value<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_45 = Rc::new(RefCell::new({ std_chrono_system_clock::now() })));
                std_filesystem___file_clock::from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef ::bind ( __tmp_45.as_pointer() ) , )
            }
        };
    }    pub fn from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t = t.const_cast();
        return {
            temporary!(__tmp_47: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_49: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_48: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_46: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_46 = Rc::new(RefCell::new(  { temporary!(__tmp_47 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind((t ).clone()) , ) }   ))); temporary!(__tmp_48, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_48.as_pointer(), LvalueRef::bind(temporary!(__tmp_49 = Rc::new(RefCell::new(6437664000_i64 ))) )) ); operator_sub_46 ( LvalueRef ::bind ( __tmp_47.as_pointer() ) , LvalueRef ::bind ( __tmp_48.as_pointer() ) , ) }   ))) )) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2504)]
pub struct std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_
{
    #[offset(0)]
    #[byte_size(2496)]
    #[array_len(312)]
    x_: Box<[u64]>,
    #[offset(2496)]
    next_: usize,
}
impl std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ { pub fn min ( ) -> u64 { return 0_u64 ;
} pub fn max ( ) -> u64 { return   ! 0_u64 >> ( (   (64 as i32 ) as u64   ) . wrapping_sub (   64_u64 as u64   ) )   ;
} pub  fn constructor_2(this: Ptr<Self>, mut value: u64 , ) { field!(this, x_).write((0..312).map(|_| 0_u64).collect::<Box<[u64 ]>>() ); field!(this, next_).write(0_usize );   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::seed ( LvalueRef::bind(this.clone()) , value , ) }   ;
} pub fn seed ( this: LvalueRef<Self> , mut value : u64 , ) { let this = this.as_pointer(); let __rhs =   value & ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } )   ;
array_elem!(this , x_, 0 ) .write( __rhs ) ;
{ let mut i : usize = 1_usize ;
;
;
'loop_: while   i < ( 312_u64 as usize )   { 'for_body: { let mut x : u64 =   array_elem!(this , x_, ( i ) . wrapping_sub ( 1_usize ) ) .read()   ;
;
;
let __rhs =   ( ( (   6364136223846793005_u64 as u64   ) . wrapping_mul (     x ^ (   x >> ( (   64_u64 as u64   ) . wrapping_sub ( 2_u64 ) )   )     ) ) . wrapping_add (   i as u64   ) ) & ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } )   ;
array_elem!(this , x_, i ) .write( __rhs ) ;
} i . prefix_inc () ;
} } field!(this , next_) .write(   312_u64 as usize   ) ;
} pub fn operator_call ( this: LvalueRef<Self> , ) -> u64 { let this = this.as_pointer(); if   field!(this , next_).read() >= ( 312_u64 as usize )   {   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::__generate ( LvalueRef::bind(this.clone()) , ) }   ;
} let mut z : u64 =   array_elem!(this , x_, field!(this , next_).read() ) .read()   ;
;
;
field!(this , next_) .with_mut(|__v| { __v. prefix_inc (); }) ;
z ^=   (   z >> 29_u64   ) & 6148914691236517205_u64   ;
z ^=   (   z << 17_u64   ) & 8202884508482404352_u64   ;
z ^=   (   z << 37_u64   ) & 18444473444759240704_u64   ;
z ^=   z >> 43_u64   ;
return z ;
} fn __generate ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut lower : u64 = (   (   1_u64 << 31_u64   ) as u64   ) . wrapping_sub ( 1_u64 ) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   i < ( 312_u64 as usize )   { 'for_body: { let mut y : u64 =   (   ( array_elem!(this , x_, i ) .read() ) & ! lower   ) | (   ( array_elem!(this , x_, (   ( ( i ) . wrapping_add ( 1_usize ) ) as u64   ) . wrapping_rem (   312_u64 as u64   ) ) .read() ) & lower   )   ;
;
;
array_elem!(this , x_, i ) .write(   ( ( array_elem!(this , x_, (   (   i as u64   ) . wrapping_add (   156_u64 as u64   )   ) . wrapping_rem (   312_u64 as u64   ) ) .read() ) ^ (   y >> 1   ) ) ^ ( if   (   y & 1_u64   ) != 0_u64   { 13043109905998158313_u64 } else { 0_u64 } )   ) ;
} i . prefix_inc () ;
} } field!(this , next_) .write( 0_usize ) ;
} }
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
    pub static icase_67: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_icase,
    ));
);
thread_local!(
    pub static collate_68: Value<std_regex_constants_syntax_option_type> = Rc::new(RefCell::new(
        std_regex_constants_syntax_option_type___cpp2rust_collate,
    ));
);
thread_local!(
    pub static ECMAScript_69: Value<std_regex_constants_syntax_option_type> = Rc::new(
        RefCell::new(std_regex_constants_syntax_option_type___cpp2rust_ECMAScript),
    );
);
thread_local!(
    pub static __multiline_70: Value<std_regex_constants_syntax_option_type> = Rc::new(
        RefCell::new(std_regex_constants_syntax_option_type___cpp2rust_multiline),
    );
);
pub fn operator_bitand_71(
    mut a: std_regex_constants_syntax_option_type,
    mut b: std_regex_constants_syntax_option_type,
) -> std_regex_constants_syntax_option_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_syntax_option_type;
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
    pub static match_default_72: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_default),
    );
);
thread_local!(
    pub static match_not_bol_73: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_bol),
    );
);
thread_local!(
    pub static match_not_eol_74: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_eol),
    );
);
thread_local!(
    pub static match_not_bow_75: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_bow),
    );
);
thread_local!(
    pub static match_not_eow_76: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_eow),
    );
);
thread_local!(
    pub static match_not_null_77: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_not_null),
    );
);
thread_local!(
    pub static match_continuous_78: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_continuous),
    );
);
thread_local!(
    pub static match_prev_avail_79: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_prev_avail),
    );
);
thread_local!(
    pub static format_default_80: Value<std_regex_constants_match_flag_type> = Rc::new(
        RefCell::new(std_regex_constants_match_flag_type___cpp2rust_default),
    );
);
pub fn operator_bitand_81(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_match_flag_type;
}
pub fn operator_bitor_82(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) | (b as u32)) as std_regex_constants_match_flag_type;
}
pub fn operator_bitnot_83(
    mut a: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return (!(a as u32)) as std_regex_constants_match_flag_type;
}
pub fn operator_bitand_assign_84(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitand_81(a.read(), b) } }, (a).clone()) {
            (__tmp_51, __tmp_50) => {
                __tmp_50.write(__tmp_51);
                __tmp_50
            }
        },
    );
}
pub fn operator_bitor_assign_85(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_pointer();
    return LvalueRef::bind(
        match ({ { operator_bitor_82(a.read(), b) } }, (a).clone()) {
            (__tmp_53, __tmp_52) => {
                __tmp_52.write(__tmp_53);
                __tmp_52
            }
        },
    );
}
thread_local!(
    pub static upper_86: Value<u32> = Rc::new(RefCell::new(1_u32));
);
thread_local!(
    pub static lower_87: Value<u32> = Rc::new(RefCell::new(2_u32));
);
thread_local!(
    pub static alpha_88: Value<u32> = Rc::new(RefCell::new(4_u32));
);
thread_local!(
    pub static digit_89: Value<u32> = Rc::new(RefCell::new(8_u32));
);
thread_local!(
    pub static xdigit_90: Value<u32> = Rc::new(RefCell::new(16_u32));
);
thread_local!(
    pub static space_91: Value<u32> = Rc::new(RefCell::new(32_u32));
);
thread_local!(
    pub static print_92: Value<u32> = Rc::new(RefCell::new(64_u32));
);
thread_local!(
    pub static graph_93: Value<u32> = Rc::new(RefCell::new(128_u32));
);
thread_local!(
    pub static cntrl_94: Value<u32> = Rc::new(RefCell::new(256_u32));
);
thread_local!(
    pub static punct_95: Value<u32> = Rc::new(RefCell::new(512_u32));
);
thread_local!(
    pub static alnum_96: Value<u32> = Rc::new(RefCell::new(1024_u32));
);
thread_local!(
    pub static blank_97: Value<u32> = Rc::new(RefCell::new(2048_u32));
);
thread_local!(
    pub static underscore_98: Value<u32> = Rc::new(RefCell::new(4096_u32));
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
            let mut __tmp_54 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_54)) {
                ((__tmp_54) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_54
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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_regex_traits_char_ {}
impl std_regex_traits_char_ {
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
            temporary!(__tmp_55: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_56: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_57: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_55,
                    Constructor::construct(
                        __tmp_55.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_56,
                    Constructor::construct(
                        __tmp_56.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(__tmp_57 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_99(
                    __return.clone(),
                    ParameterObject::bind(__tmp_55.as_pointer()),
                    ParameterObject::bind(__tmp_56.as_pointer()),
                    LvalueRef::bind(__tmp_57.as_pointer()),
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
                    let mut __tmp_58 = {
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
                        (*__b0).push(__tmp_58);
                        (*__b0).push(0)
                    })
                };
            }
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        }
        __return.write((*key.borrow_mut()).take_chars());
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
                    let mut __tmp_59 = {
                        {
                            std___cpp2rust_regex_ctype::to_lower_3({
                                std___cpp2rust_regex_ctype::narrow_7(first.read(), '\0' as i8)
                            })
                        }
                    };
                    name.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_59);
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
                        names_100.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .with_c_str(|__s| {
                        (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
                    }) {
                        let mut mask: u32 = {
                            let __idx0 = (i) as usize;
                            masks_101.with(|rc| rc.borrow()[__idx0])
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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_regex_traits_wchar_t_ {}
impl std_regex_traits_wchar_t_ {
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
    pub fn transform_5_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_60: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_3(__return.clone(), (first ).clone() , (last ).clone() , LvalueRef::bind(temporary!(__tmp_60 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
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
                    let mut __tmp_61 = {
                        {
                            std___cpp2rust_regex_ctype::to_lower_3({
                                std___cpp2rust_regex_ctype::narrow_8(first.read(), '\0' as i8)
                            })
                        }
                    };
                    name.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(__tmp_61);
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
                        names_102.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .with_c_str(|__s| {
                        (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] == *__s
                    }) {
                        let mut mask: u32 = {
                            let __idx0 = (i) as usize;
                            masks_103.with(|rc| rc.borrow()[__idx0])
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
    pub fn translate(
        this: LvalueRef<Const<Self>>,
        mut c: i8,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> i8 {
        let this = this.const_cast();
        let traits = traits.const_cast();
        if (({
            operator_bitand_71(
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
            operator_bitand_71(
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
            operator_bitand_71(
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
            operator_bitand_71(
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
                temporary!(__tmp_62: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_63: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_62 = Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                    );
                    temporary!(
                        __tmp_63 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                            (text.decay()).to_last()
                        )))
                    );
                    std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , key.clone() , ParameterObject::bind(__tmp_62.as_pointer()) , ParameterObject::bind(__tmp_63.as_pointer()) , )
                }
            });
            return {
                temporary!(__tmp_65: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_66: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_64: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_68: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_69: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_67: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ( ( *temporary!(__tmp_64,   { temporary!(__tmp_65 = Rc::new(RefCell::new(RandomAccessIterator::Vec( from .decay()  ) ))); temporary!(__tmp_66 = Rc::new(RefCell::new(RandomAccessIterator::Vec((from .decay() ).to_last()) ))); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , __tmp_64.as_pointer() , ParameterObject::bind(__tmp_65.as_pointer()) , ParameterObject::bind(__tmp_66.as_pointer()) , ) }   ) .upgrade().deref()  ).compare_chars(( *key.borrow()  ).chars()).is_le() ) && ( ( *key.borrow()  ).compare_chars(( *temporary!(__tmp_67,   { temporary!(__tmp_68 = Rc::new(RefCell::new(RandomAccessIterator::Vec( to .decay()  ) ))); temporary!(__tmp_69 = Rc::new(RefCell::new(RandomAccessIterator::Vec((to .decay() ).to_last()) ))); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , __tmp_67.as_pointer() , ParameterObject::bind(__tmp_68.as_pointer()) , ParameterObject::bind(__tmp_69.as_pointer()) , ) }   ) .upgrade().deref()  ).chars()).is_le() )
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
                temporary!(__tmp_70: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_71: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_70 = Rc::new(RefCell::new(RandomAccessIterator::Vec(text.decay())))
                    );
                    temporary!(
                        __tmp_71 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                            (text.decay()).to_last()
                        )))
                    );
                    std_regex_traits_char_::transform_primary_6_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind((traits ).clone()) , key.clone() , ParameterObject::bind(__tmp_70.as_pointer()) , ParameterObject::bind(__tmp_71.as_pointer()) , )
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
            operator_bitand_71(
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
            operator_bitand_71(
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
            operator_bitand_71(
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
            operator_bitand_71(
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
                    temporary!(__tmp_72: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(from.clone(), 1_usize , first , LvalueRef::bind(temporary!(__tmp_72 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
                }
            );
            object!(
                to,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |to| {
                    temporary!(__tmp_73: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(to.clone(), 1_usize , last , LvalueRef::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
                }
            );
            object!(
                text,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |text| {
                    temporary!(__tmp_74: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text.clone(), 1_usize , c , LvalueRef::bind(temporary!(__tmp_74 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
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
                temporary!(__tmp_75: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_76: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(__tmp_75, {
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind((traits).clone()),
                            __tmp_75.as_pointer(),
                            {
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(from .as_pointer() ) , )
                            },
                            {
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(from .as_pointer() ) , )
                            },
                        )
                    });
                    operator_le_14(
                        LvalueRef::bind(__tmp_75.as_pointer()),
                        LvalueRef::bind(key.as_pointer()),
                    )
                }) && ({
                    temporary!(__tmp_76, {
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind((traits).clone()),
                            __tmp_76.as_pointer(),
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
                        LvalueRef::bind(__tmp_76.as_pointer()),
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
                    temporary!(__tmp_77: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text.clone(), 1_usize , c , LvalueRef::bind(temporary!(__tmp_77 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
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
    #[byte_size(1)]
    pub traits: std_regex_traits_char_,
}
impl std___cpp2rust_regex_automaton_std_regex_traits_char__ {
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
        field!(this, traits).write({ (*_a0.upgrade().deref()).traits });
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
    #[byte_size(1)]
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
        field!(this, traits).write(field!(_a0, traits).read());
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
        field!(this, traits).write({ (*_a0.upgrade().deref()).traits });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_basic_regex_char__std_regex_traits_char__ {
    #[offset(0)]
    flags_: std_regex_constants_syntax_option_type,
    #[offset(4)]
    #[byte_size(1)]
    traits_: std_regex_traits_char_,
    #[offset(8)]
    #[byte_size(16)]
    automaton_: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___,
}
impl std_basic_regex_char__std_regex_traits_char__ {
    pub fn constructor_4(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    ) {
        let other = other.const_cast();
        field!(this, flags_).write(field!(other, flags_).read());
        field!(this, traits_).write(field!(other, traits_).read());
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
        field!(this, traits_).write({ (*other.upgrade().deref()).traits_ });
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(
            field_ptr!(this, automaton_),
            RvalueRef::bind(field_ptr!(other, automaton_)),
        );
    }
    pub fn __cpp2rust_automaton(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>>
    {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, automaton_));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_basic_regex_wchar_t__std_regex_traits_wchar_t__ {
    #[offset(0)]
    flags_: std_regex_constants_syntax_option_type,
    #[offset(4)]
    #[byte_size(1)]
    traits_: std_regex_traits_wchar_t_,
    #[offset(8)]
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
        field!(this, traits_).write(field!(other, traits_).read());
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
        field!(this, traits_).write({ (*other.upgrade().deref()).traits_ });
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(144)]
pub struct std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    begin_: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    end_: Ptr<i8>,
    #[offset(16)]
    #[byte_size(8)]
    regex_: Ptr<std_basic_regex_char__std_regex_traits_char__>,
    #[offset(24)]
    flags_: std_regex_constants_match_flag_type,
    #[offset(32)]
    #[byte_size(112)]
    match__: std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
}
impl std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    > {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, match__));
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__> {
        let this = this.as_pointer();
        if ! ( field!((  { std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), matched).read() ) { return LvalueRef ::bind ( (this ).clone() ) ;
}
        let mut previous : Ptr< i8 > = field!((  { std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), second).cloned() ;
        let mut start: Ptr<i8> = (previous).clone();
        if {
            field!((  { std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), first).cloned()
        } == {
            field!((  { std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), second).cloned()
        } {
            if { (start).clone() } == { field!(this, end_).cloned() } {
                field!(this, regex_)
                    .write(Ptr::<std_basic_regex_char__std_regex_traits_char__>::null());
                return LvalueRef::bind((this).clone());
            }
            if {
                regex_search_126(
                    (start).clone(),
                    field!(this, end_).cloned(),
                    LvalueRef::bind(field_ptr!(this, match__)),
                    LvalueRef::bind(field!(this, regex_).cloned()),
                    {
                        operator_bitor_82(
                            {
                                operator_bitor_82(
                                    field!(this, flags_).read(),
                                    32 as std_regex_constants_match_flag_type,
                                )
                            },
                            64 as std_regex_constants_match_flag_type,
                        )
                    },
                )
            } {
                {
                    std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::extend_prefix(
                        LvalueRef::bind(this.clone()),
                        (previous).clone(),
                    )
                };
                return LvalueRef::bind((this).clone());
            }
            start.prefix_inc();
        }
        operator_bitor_assign_85(
            LvalueRef::bind(field_ptr!(this, flags_)),
            128 as std_regex_constants_match_flag_type,
        );
        if {
            regex_search_126(
                (start).clone(),
                field!(this, end_).cloned(),
                LvalueRef::bind(field_ptr!(this, match__)),
                LvalueRef::bind(field!(this, regex_).cloned()),
                field!(this, flags_).read(),
            )
        } {
            {
                std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::extend_prefix(
                    LvalueRef::bind(this.clone()),
                    (previous).clone(),
                )
            };
        } else {
            field!(this, regex_)
                .write(Ptr::<std_basic_regex_char__std_regex_traits_char__>::null());
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(
        this: LvalueRef<Self>,
        __return: Ptr<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__> =
            __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::operator_inc_8(
            LvalueRef::bind((this).clone()),
        );
        _returned_old.release();
        return;
    }
    fn extend_prefix(this: LvalueRef<Self>, mut previous: Ptr<i8>) {
        let this = this.as_pointer();
        field!(field!(field!(this, match__), prefix_), first).write((previous).clone());
        field!(field!(field!(this, match__), prefix_), matched).write(
            { field!(field!(field!(this, match__), prefix_), first).cloned() } != {
                field!(field!(field!(this, match__), prefix_), second).cloned()
            },
        );
        field!(field!(this, match__), begin_).write(field!(this, begin_).cloned());
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, begin_).write({ (*_a0.upgrade().deref()).begin_.clone() });
        field!(this, end_).write({ (*_a0.upgrade().deref()).end_.clone() });
        field!(this, regex_).write({ (*_a0.upgrade().deref()).regex_.clone() });
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::constructor_5(field_ptr!(this, match__), RvalueRef::bind(field_ptr!(_a0 , match__) )) ;
    }
}
impl IteratorTraits for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    type DifferenceType = isize;
    type ValueType =
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
    type Pointer =
        Ptr<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>;
    type Reference = LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    >;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(144)]
pub struct std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    begin_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    end_: Ptr<i32>,
    #[offset(16)]
    #[byte_size(8)]
    regex_: Ptr<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>,
    #[offset(24)]
    flags_: std_regex_constants_match_flag_type,
    #[offset(32)]
    #[byte_size(112)]
    match__: std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
}
impl std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    > {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, match__));
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__> {
        let this = this.as_pointer();
        if ! ( field!((  { std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), matched).read() ) { return LvalueRef ::bind ( (this ).clone() ) ;
}
        let mut previous : Ptr< i32 > = field!((  { std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), second).cloned() ;
        let mut start: Ptr<i32> = (previous).clone();
        if {
            field!((  { std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), first).cloned()
        } == {
            field!((  { std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), second).cloned()
        } {
            if { (start).clone() } == { field!(this, end_).cloned() } {
                field!(this, regex_)
                    .write(Ptr::<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>::null());
                return LvalueRef::bind((this).clone());
            }
            if {
                regex_search_127(
                    (start).clone(),
                    field!(this, end_).cloned(),
                    LvalueRef::bind(field_ptr!(this, match__)),
                    LvalueRef::bind(field!(this, regex_).cloned()),
                    {
                        operator_bitor_82(
                            {
                                operator_bitor_82(
                                    field!(this, flags_).read(),
                                    32 as std_regex_constants_match_flag_type,
                                )
                            },
                            64 as std_regex_constants_match_flag_type,
                        )
                    },
                )
            } {
                {
                    std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::extend_prefix ( LvalueRef::bind(this.clone()) , (previous ).clone() , )
                };
                return LvalueRef::bind((this).clone());
            }
            start.prefix_inc();
        }
        operator_bitor_assign_85(
            LvalueRef::bind(field_ptr!(this, flags_)),
            128 as std_regex_constants_match_flag_type,
        );
        if {
            regex_search_127(
                (start).clone(),
                field!(this, end_).cloned(),
                LvalueRef::bind(field_ptr!(this, match__)),
                LvalueRef::bind(field!(this, regex_).cloned()),
                field!(this, flags_).read(),
            )
        } {
            {
                std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::extend_prefix ( LvalueRef::bind(this.clone()) , (previous ).clone() , )
            };
        } else {
            field!(this, regex_)
                .write(Ptr::<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>::null());
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(
        this: LvalueRef<Self>,
        __return: Ptr<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__> =
            __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::operator_inc_8(
            LvalueRef::bind((this).clone()),
        );
        _returned_old.release();
        return;
    }
    fn extend_prefix(this: LvalueRef<Self>, mut previous: Ptr<i32>) {
        let this = this.as_pointer();
        field!(field!(field!(this, match__), prefix_), first).write((previous).clone());
        field!(field!(field!(this, match__), prefix_), matched).write(
            { field!(field!(field!(this, match__), prefix_), first).cloned() } != {
                field!(field!(field!(this, match__), prefix_), second).cloned()
            },
        );
        field!(field!(this, match__), begin_).write(field!(this, begin_).cloned());
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, begin_).write({ (*_a0.upgrade().deref()).begin_.clone() });
        field!(this, end_).write({ (*_a0.upgrade().deref()).end_.clone() });
        field!(this, regex_).write({ (*_a0.upgrade().deref()).regex_.clone() });
        field!(this, flags_).write({ (*_a0.upgrade().deref()).flags_ });
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___::constructor_5(field_ptr!(this, match__), RvalueRef::bind(field_ptr!(_a0 , match__) )) ;
    }
}
impl IteratorTraits for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    type DifferenceType = isize;
    type ValueType =
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___;
    type Pointer =
        Ptr<std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___>;
    type Reference = LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    >;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(144)]
pub struct std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { #[offset(0)] #[byte_size(8)] begin_ : RandomAccessIterator<i8> , #[offset(8)] #[byte_size(8)] end_ : RandomAccessIterator<i8> , #[offset(16)] #[byte_size(8)] regex_ : Ptr< std_basic_regex_char__std_regex_traits_char__ > , #[offset(24)] flags_ : std_regex_constants_match_flag_type , #[offset(32)] #[byte_size(112)] match__ : std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ , }
impl std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , match__) ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ > { let this = this.as_pointer(); if ! ( field!((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast(), matched).read() ) { return LvalueRef ::bind ( (this ).clone() ) ;
} object!(previous,  RandomAccessIterator<i8>  , |previous| Constructor::construct( previous.clone() , ((field_ptr!((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast() , second) ).bind_lvalue_const(),)) ); ;
;
object!(start,  RandomAccessIterator<i8>  , |start| Constructor::construct( start.clone() , ((previous .as_pointer() ).bind_lvalue_const(),)) ); ;
;
if Cpp17EqualityComparable::is_equal((field_ptr!((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast() , first) ).bind_lvalue_const(), (field_ptr!((  { std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(field_ptr!(this , match__) ) , 0_usize , ) }   ).const_cast() , second) ).bind_lvalue_const()) { if Cpp17EqualityComparable::is_equal((start .as_pointer() ).bind_lvalue_const(), (field_ptr!(this , end_) ).bind_lvalue_const()) { field!(this , regex_) .write( Ptr::<std_basic_regex_char__std_regex_traits_char__>::null() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} if { temporary!(__tmp_78: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_79: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_78, Constructor::construct( __tmp_78.as_pointer() , ((start .as_pointer() ).bind_lvalue_const(),)) ); temporary!(__tmp_79, Constructor::construct( __tmp_79.as_pointer() , ((field_ptr!(this , end_) ).bind_lvalue_const(),)) ); regex_search_128 ( ParameterObject::bind(__tmp_78.as_pointer()) , ParameterObject::bind(__tmp_79.as_pointer()) , LvalueRef ::bind ( field_ptr!(this , match__) ) , LvalueRef ::bind ( field!(this , regex_).cloned() ) ,   { operator_bitor_82 (   { operator_bitor_82 ( field!(this , flags_).read() ,  32 as std_regex_constants_match_flag_type   , ) }   ,  64 as std_regex_constants_match_flag_type   , ) }   , ) }   } { { temporary!(__tmp_80: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_80, Constructor::construct( __tmp_80.as_pointer() , ((previous .as_pointer() ).bind_lvalue_const(),)) ); std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::extend_prefix ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_80.as_pointer()) , ) }   } ;
return LvalueRef ::bind ( (this ).clone() ) ;
} PrefixIncrement::prefix_increment((start .as_pointer() ).bind_lvalue()).as_pointer() ;
} operator_bitor_assign_85 ( LvalueRef ::bind ( field_ptr!(this , flags_) ) ,  128 as std_regex_constants_match_flag_type   , ) ;
if { temporary!(__tmp_81: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_82: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_81, Constructor::construct( __tmp_81.as_pointer() , ((start .as_pointer() ).bind_lvalue_const(),)) ); temporary!(__tmp_82, Constructor::construct( __tmp_82.as_pointer() , ((field_ptr!(this , end_) ).bind_lvalue_const(),)) ); regex_search_128 ( ParameterObject::bind(__tmp_81.as_pointer()) , ParameterObject::bind(__tmp_82.as_pointer()) , LvalueRef ::bind ( field_ptr!(this , match__) ) , LvalueRef ::bind ( field!(this , regex_).cloned() ) , field!(this , flags_).read() , ) }   } { { temporary!(__tmp_83: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_83, Constructor::construct( __tmp_83.as_pointer() , ((previous .as_pointer() ).bind_lvalue_const(),)) ); std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::extend_prefix ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_83.as_pointer()) , ) }   } ;
} else { field!(this , regex_) .write( Ptr::<std_basic_regex_char__std_regex_traits_char__>::null() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_9 ( this: LvalueRef<Self> , __return: Ptr< std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ > , mut _a0 : i32 , ) { let this = this.as_pointer(); let old: Ptr< std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ >  = __return.clone(); __return .write ( (  * this .upgrade().deref()   ).clone() ) ;
; let _returned_old = ::libcc2rs::ReturnGuard::new({ let __object = __return.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0))); } }) ;
;
std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ :: operator_inc_8 ( LvalueRef::bind((this ).clone()) , ) ;
_returned_old.release(); return ;
;
} fn extend_prefix ( this: LvalueRef<Self> , previous : ParameterObject<RandomAccessIterator<i8> > , ) { let previous = previous.as_pointer(); let this = this.as_pointer(); CopyAssignable::copy_assign((field_ptr!(field_ptr!(field_ptr!(this , match__) , prefix_) , first) ).bind_lvalue(), ((previous ).clone()).bind_lvalue_const()).as_pointer() ;
let __rhs = NotEqualComparable::is_not_equal((field_ptr!(field_ptr!(field_ptr!(this , match__) , prefix_) , first) ).bind_lvalue_const(), (field_ptr!(field_ptr!(field_ptr!(this , match__) , prefix_) , second) ).bind_lvalue_const()) ;
field!(field!(field!(this , match__), prefix_), matched) .write( __rhs ) ;
CopyAssignable::copy_assign((field_ptr!(field_ptr!(this , match__) , begin_) ).bind_lvalue(), (field_ptr!(this , begin_) ).bind_lvalue_const()).as_pointer() ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ >, ) { let _a0 = _a0.as_pointer(); Constructor::construct( field_ptr!(this, begin_) , ((field_ptr!(_a0 , begin_) ).bind_rvalue(),)) ;
Constructor::construct( field_ptr!(this, end_) , ((field_ptr!(_a0 , end_) ).bind_rvalue(),)) ;
field!(this, regex_).write({ (*_a0.upgrade().deref()) . regex_ .clone() } ); field!(this, flags_).write({ (*_a0.upgrade().deref()) . flags_  } ); std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::constructor_5(field_ptr!(this, match__), RvalueRef::bind(field_ptr!(_a0 , match__) )) ;
} }
impl IteratorTraits for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type DifferenceType = isize ; type ValueType = std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ ; type Pointer = Ptr< std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ > ; type Reference = LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >>; type IteratorCategory = ForwardIteratorTag ; }
pub fn __cpp2rust_regex_run_129(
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
        operator_eq_33(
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
                        next_130(
                            (first).clone(),
                            field!({ ((*executor.borrow()).results).element(i) }, first).read()
                                as isize,
                        )
                    };
                    match_.second = {
                        next_130(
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
pub fn __cpp2rust_regex_run_131(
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
        operator_eq_34(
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
                        next_132(
                            (first).clone(),
                            field!({ ((*executor.borrow()).results).element(i) }, first).read()
                                as isize,
                        )
                    };
                    match_.second = {
                        next_132(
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
pub fn __cpp2rust_regex_run_133(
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
        operator_eq_33(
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
    object!(executor,  std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  , |executor| { temporary!(__tmp_84: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_85: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::constructor_1(executor.clone(), ParameterObject::bind(temporary!(__tmp_84, Constructor::construct( __tmp_84.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_85, Constructor::construct( __tmp_85.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )) , LvalueRef::bind((automaton ).clone() ), flags )  });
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
            temporary!(__tmp_86: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_87: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_86,
                    Constructor::construct(
                        __tmp_86.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_87,
                    Constructor::construct(
                        __tmp_87.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind((results ).clone()) , ParameterObject::bind(__tmp_86.as_pointer()) , ParameterObject::bind(__tmp_87.as_pointer()) , 0_usize , )
            }
        };
        return false;
    }
    {
        temporary!(__tmp_88: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_89: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_88,
                Constructor::construct(
                    __tmp_88.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_89,
                Constructor::construct(
                    __tmp_89.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind((results ).clone()) , ParameterObject::bind(__tmp_88.as_pointer()) , ParameterObject::bind(__tmp_89.as_pointer()) , field!(automaton, subexpressions).read() , )
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < { field!(automaton, subexpressions).read() } {
            'for_body: {
                if field!({ ((*executor.borrow()).results).element(i) }, matched).read() {
                    object!(match_, std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1());
                    {
                        temporary!(__tmp_91: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_90: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        MoveAssignable::move_assign(
                            (field_ptr!(match_.as_pointer(), first)).bind_lvalue(),
                            (temporary!(__tmp_90, {
                                temporary!(
                                    __tmp_91,
                                    Constructor::construct(
                                        __tmp_91.as_pointer(),
                                        (((first).clone()).bind_lvalue_const(),)
                                    )
                                );
                                next_134(
                                    __tmp_90.as_pointer(),
                                    ParameterObject::bind(__tmp_91.as_pointer()),
                                    field!({ ((*executor.borrow()).results).element(i) }, first)
                                        .read() as isize,
                                )
                            }))
                            .bind_rvalue(),
                        )
                        .as_pointer()
                    };
                    {
                        temporary!(__tmp_93: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_92: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        MoveAssignable::move_assign(
                            (field_ptr!(match_.as_pointer(), second)).bind_lvalue(),
                            (temporary!(__tmp_92, {
                                temporary!(
                                    __tmp_93,
                                    Constructor::construct(
                                        __tmp_93.as_pointer(),
                                        (((first).clone()).bind_lvalue_const(),)
                                    )
                                );
                                next_134(
                                    __tmp_92.as_pointer(),
                                    ParameterObject::bind(__tmp_93.as_pointer()),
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
        field!(this, end_).write(({ distance_135((first).clone(), (last).clone()) }) as i64);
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
        if (({ operator_bitand_81(flags, 128 as std_regex_constants_match_flag_type) }) as u32)
            != 0_u32
        {
            operator_bitand_assign_84(LvalueRef::bind(field_ptr!(this, flags_)), {
                operator_bitnot_83({
                    operator_bitor_82(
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
            operator_bitand_81(
                field!(this, flags_).read(),
                64 as std_regex_constants_match_flag_type,
            )
        }) as u32)
            != 0_u32
        {
            return false;
        }
        operator_bitor_assign_85(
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
                    let __rhs = field!(this, current_).read();
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        first
                    )
                    .write(__rhs);
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_end => {
                    {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_end ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second).read() , 0 , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , matched).read() , )
                    };
                    let __rhs = field!(this, current_).read();
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        second
                    )
                    .write(__rhs);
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
            match { field!(last, kind).read()  } { __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat  => { return if ( ! ( field!(this , found_).read() ) ) && (   { std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::may_repeat ( LvalueRef::bind(this.clone()) , field!(last, id).read() , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat , ) }   ) { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , alt).read() } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative  => { if   ( (   { operator_bitand_71 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
} ( { std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge , field!(last, id).read() , 0_i64 , 0 , field!(this , found_).read() , ) } ) ;
field!(this , found_) .write( false ) ;
return field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge  => { field!(this , found_) .write( ( field!(this , found_).read() ) || ( field!(last, flag).read() ) ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin  => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , first) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, _ => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , second) .write( __rhs ) ;
let __rhs = field!(last, flag).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , matched) .write( __rhs ) ;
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
        let __rhs = field!(this, current_).read();
        ({ ((*this.upgrade().deref()).repeat_position_).element(id as usize) }).write(__rhs);
        let __rhs = if moved { 1 } else { count + 1 };
        ({ ((*this.upgrade().deref()).repeat_count_).element(id as usize) }).write(__rhs);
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
            operator_bitand_71(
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
                    operator_bitand_81(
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
            operator_bitand_71(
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
            operator_bitand_71(
                field!(field!(this, automaton_).cloned(), flags).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32)
            && ((({
                operator_bitand_71(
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
                operator_bitand_81(
                    field!(this, flags_).read(),
                    1 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32
            {
                return false;
            }
            if (({
                operator_bitand_81(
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
                operator_bitand_81(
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
                operator_bitand_81(
                    field!(this, flags_).read(),
                    4 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32))
            || ((field!(this, current_).read() == field!(this, end_).read())
                && ((({
                    operator_bitand_81(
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
                operator_bitand_81(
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
        field!(this, end_).write(({ distance_136((first).clone(), (last).clone()) }) as i64);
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
        if (({ operator_bitand_81(flags, 128 as std_regex_constants_match_flag_type) }) as u32)
            != 0_u32
        {
            operator_bitand_assign_84(LvalueRef::bind(field_ptr!(this, flags_)), {
                operator_bitnot_83({
                    operator_bitor_82(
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
            operator_bitand_81(
                field!(this, flags_).read(),
                64 as std_regex_constants_match_flag_type,
            )
        }) as u32)
            != 0_u32
        {
            return false;
        }
        operator_bitor_assign_85(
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
                    let __rhs = field!(this, current_).read();
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        first
                    )
                    .write(__rhs);
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_end => {
                    {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_end ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second).read() , 0 , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , matched).read() , )
                    };
                    let __rhs = field!(this, current_).read();
                    field!(
                        { ((*this.upgrade().deref()).captures_).element(state.index) },
                        second
                    )
                    .write(__rhs);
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
            match { field!(last, kind).read()  } { __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat  => { return if ( ! ( field!(this , found_).read() ) ) && (   { std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::may_repeat ( LvalueRef::bind(this.clone()) , field!(last, id).read() , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat , ) }   ) { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , alt).read() } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative  => { if   ( (   { operator_bitand_71 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
} ( { std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge , field!(last, id).read() , 0_i64 , 0 , field!(this , found_).read() , ) } ) ;
field!(this , found_) .write( false ) ;
return field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge  => { field!(this , found_) .write( ( field!(this , found_).read() ) || ( field!(last, flag).read() ) ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin  => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , first) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, _ => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , second) .write( __rhs ) ;
let __rhs = field!(last, flag).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , matched) .write( __rhs ) ;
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
        let __rhs = field!(this, current_).read();
        ({ ((*this.upgrade().deref()).repeat_position_).element(id as usize) }).write(__rhs);
        let __rhs = if moved { 1 } else { count + 1 };
        ({ ((*this.upgrade().deref()).repeat_count_).element(id as usize) }).write(__rhs);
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
            operator_bitand_71(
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
                    operator_bitand_81(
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
            operator_bitand_71(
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
            operator_bitand_71(
                field!(field!(this, automaton_).cloned(), flags).read(),
                16 as std_regex_constants_syntax_option_type,
            )
        }) as u32)
            != 0_u32)
            && ((({
                operator_bitand_71(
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
                operator_bitand_81(
                    field!(this, flags_).read(),
                    1 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32
            {
                return false;
            }
            if (({
                operator_bitand_81(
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
                operator_bitand_81(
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
                operator_bitand_81(
                    field!(this, flags_).read(),
                    4 as std_regex_constants_match_flag_type,
                )
            }) as u32)
                != 0_u32))
            || ((field!(this, current_).read() == field!(this, end_).read())
                && ((({
                    operator_bitand_81(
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
                operator_bitand_81(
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
field!(this, text_).write(vec![0] ); field!(this, begin_).write(0_i64 ); { temporary!(__tmp_94: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_95: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));field!(this, end_).write(  ( { temporary!(__tmp_94, Constructor::construct( __tmp_94.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_95, Constructor::construct( __tmp_95.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) ); distance_137 ( ParameterObject::bind(__tmp_94.as_pointer()) , ParameterObject::bind(__tmp_95.as_pointer()) , ) } ) as i64   ); } field!(this, current_).write(0_i64 ); CxxVector::construct( field_ptr!(this, captures_) , ( field!(automaton, subexpressions).read()  ,)) ;
field!(this, flags_).write(flags ); field!(this, whole_).write(false ); field!(this, found_).write(false ); field!(this, longest_).write(  - 1_i32 as i64   ); CxxVector::construct( field_ptr!(this, repeat_position_) , ( { ((*automaton.upgrade().deref()) . states ).size()  } ,)) ;
CxxVector::construct( field_ptr!(this, repeat_count_) , ( { ((*automaton.upgrade().deref()) . states ).size()  } ,)) ;
CxxVector::construct( field_ptr!(this, frames_) , ()) ;
if   ( (   { operator_bitand_81 ( flags ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   { operator_bitand_assign_84 ( LvalueRef ::bind ( field_ptr!(this , flags_) ) ,   { operator_bitnot_83 (     { operator_bitor_82 (  1 as std_regex_constants_match_flag_type   ,  4 as std_regex_constants_match_flag_type   , ) }     , ) }   , ) ;
} { temporary!(__tmp_96: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_96, Constructor::construct( __tmp_96.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) ); std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::load_4 ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_96.as_pointer()) , RandomAccessIteratorTag , ) }   } ;
} pub fn match_ ( this: LvalueRef<Self> , ) -> bool { let this = this.as_pointer(); field!(this , whole_) .write( true ) ;
return   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this.clone()) , 0_i64 , ) }   ;
} pub fn search ( this: LvalueRef<Self> , ) -> bool { let this = this.as_pointer(); if   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this.clone()) , 0_i64 , ) }   { return true ;
} if   ( (   { operator_bitand_81 ( field!(this , flags_).read() ,  64 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   { return false ;
} operator_bitor_assign_85 ( LvalueRef ::bind ( field_ptr!(this , flags_) ) ,  128 as std_regex_constants_match_flag_type   , ) ;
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
let __rhs = field!(this , current_).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , first) .write( __rhs ) ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_subexpr_end  => {   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_end ,   state . index as i64   , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second).read() , 0 , field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , matched).read() , ) }   ;
let __rhs = field!(this , current_).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element( state . index  ) }  , second) .write( __rhs ) ;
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
panic!("ub: non-void function does not return a value") } fn resume ( this: LvalueRef<Self> , last: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >>, ) -> i64 { let this = this.as_pointer(); let last = last.const_cast(); 'switch: { match { field!(last, kind).read()  } { __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat  => { return if ( ! ( field!(this , found_).read() ) ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::may_repeat ( LvalueRef::bind(this.clone()) , field!(last, id).read() , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat , ) }   ) { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , alt).read() } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat  => { let __rhs = field!(last, position).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
let __rhs = field!(last, count).read() ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   field!(last, id).read() as usize    ) }) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative  => { if   ( (   { operator_bitand_71 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { return if field!(this , found_).read() {   - 1_i32 as i64   } else { field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() } ;
} ( { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this.clone()) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge , field!(last, id).read() , 0_i64 , 0 , field!(this , found_).read() , ) } ) ;
field!(this , found_) .write( false ) ;
return field!( { ((*field!(this , automaton_).cloned().upgrade().deref()) . states ).element(   field!(last, id).read() as usize    ) }  , next).read() ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge  => { field!(this , found_) .write( ( field!(this , found_).read() ) || ( field!(last, flag).read() ) ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin  => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , first) .write( __rhs ) ;
return   - 1_i32 as i64   ;
}, _ => { let __rhs = field!(last, position).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , second) .write( __rhs ) ;
let __rhs = field!(last, flag).read() ;
field!( { ((*this .upgrade().deref()) . captures_ ).element(   field!(last, id).read() as usize    ) }  , matched) .write( __rhs ) ;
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
let __rhs = field!(this , current_).read() ;
({ ((*this .upgrade().deref()) . repeat_position_ ).element(   id as usize    ) }) .write( __rhs ) ;
let __rhs = if moved { 1 } else {   count + 1   } ;
({ ((*this .upgrade().deref()) . repeat_count_ ).element(   id as usize    ) }) .write( __rhs ) ;
return true ;
} fn match_back_reference ( this: LvalueRef<Self> , group: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >>, ) -> bool { let this = this.as_pointer(); let group = group.const_cast(); if ! ( field!(group, matched).read() ) { return false ;
} let mut length : i64 =  { field!(group, second).read()  } - { field!(group, first).read()  }  ;
;
;
if   length > ( field!(this , end_).read() - field!(this , current_).read() )   { return false ;
} let mut icase : bool =   ( (   { operator_bitand_71 ( field!(field!(this , automaton_).cloned(), flags).read() ,  1 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   ;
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
} fn accept ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if (   ( field!(this , whole_).read() ) && (   field!(this , current_).read() != field!(this , end_).read()   )   ) || (   (   field!(this , current_).read() == field!(this , begin_).read()   ) && (   ( (   { operator_bitand_81 ( field!(this , flags_).read() ,  32 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) { ;
return ;
;
} field!(this , found_) .write( true ) ;
if   ( (   { operator_bitand_71 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   { CopyAssignable::copy_assign((field_ptr!(this , results) ).bind_lvalue(), (field_ptr!(this , captures_) ).bind_lvalue_const()).as_pointer() ;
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
} fn is_multiline ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return (   ( (   { operator_bitand_71 ( field!(field!(this , automaton_).cloned(), flags).read() ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   ) && (   ( (   { operator_bitand_71 ( field!(field!(this , automaton_).cloned(), flags).read() ,  2048 as std_regex_constants_syntax_option_type   , ) }   ) as u32 ) != 0_u32   ) ;
} fn ends_line ( mut c : i8 , ) -> bool { return (   ( c as i32 ) == ( ( '\n' as i8 ) as i32 )   ) || (   ( c as i32 ) == ( ( '\r' as i8 ) as i32 )   ) ;
} fn at_line_begin ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); if   field!(this , current_).read() == field!(this , begin_).read()   { if   ( (   { operator_bitand_81 ( field!(this , flags_).read() ,  1 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   { return false ;
} if   ( (   { operator_bitand_81 ( field!(this , flags_).read() ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) == 0_u32   { return true ;
} } return (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this.clone()) , ) }   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this.clone()) , ) }   , ) }   ) ;
} fn at_line_end ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); if   field!(this , current_).read() == field!(this , end_).read()   { return   ( (   { operator_bitand_81 ( field!(this , flags_).read() ,  2 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) == 0_u32   ;
} return (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this.clone()) , ) }   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this.clone()) , field!(this , current_).read() , ) }   , ) }   ) ;
} fn is_word ( this: LvalueRef<Const<Self>> , mut c : i8 , ) -> bool { let this = this.const_cast(); let name : Value<Box<[ i8 ]> > = Rc::new(RefCell::new(Box::<[_]>::from( [   ( 'w' as i8 ) as i8   , ] ) )) ;
;
;
return   { std_regex_traits_char_::isctype ( LvalueRef::bind(field_ptr!(field!(this , automaton_).cloned() , traits) ) , c ,   { std_regex_traits_char_::lookup_classname_8_const_char_ptr ( LvalueRef::bind(field_ptr!(field!(this , automaton_).cloned() , traits) ) , name .decay() , name .decay() . offset ( ( 1 ) as isize ) , false , ) }   , ) }   ;
} fn at_word_boundary ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); if (   (   field!(this , current_).read() == field!(this , begin_).read()   ) && (   ( (   { operator_bitand_81 ( field!(this , flags_).read() ,  4 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) || (   (   field!(this , current_).read() == field!(this , end_).read()   ) && (   ( (   { operator_bitand_81 ( field!(this , flags_).read() ,  8 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) { return false ;
} let mut left : bool = (   (   field!(this , current_).read() != field!(this , begin_).read()   ) || (   ( (   { operator_bitand_81 ( field!(this , flags_).read() ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32 ) != 0_u32   )   ) && (   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this.clone()) , ) }   , ) }   ) ;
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
pub fn regex_search_126(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    results: LvalueRef<
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let results = results.as_pointer();
    let re = re.const_cast();
    return {
        __cpp2rust_regex_run_129(
            first,
            last,
            LvalueRef::bind((results).clone()),
            LvalueRef::bind((re).clone()),
            flags,
            false,
        )
    };
}
pub fn regex_search_127(
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    results: LvalueRef<
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let results = results.as_pointer();
    let re = re.const_cast();
    return {
        __cpp2rust_regex_run_131(
            first,
            last,
            LvalueRef::bind((results).clone()),
            LvalueRef::bind((re).clone()),
            flags,
            false,
        )
    };
}
pub fn regex_search_128(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    results: LvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let results = results.as_pointer();
    let re = re.const_cast();
    {
        temporary!(__tmp_97: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_97,
                Constructor::construct(
                    __tmp_97.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_98,
                Constructor::construct(
                    __tmp_98.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            __cpp2rust_regex_run_133(
                ParameterObject::bind(__tmp_97.as_pointer()),
                ParameterObject::bind(__tmp_98.as_pointer()),
                LvalueRef::bind((results).clone()),
                LvalueRef::bind((re).clone()),
                flags,
                false,
            )
        };
    };
}
thread_local!(
    static names_100: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    static masks_101: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    static names_102: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    static masks_103: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    pub static preferred_separator_138: Value<i8> = Rc::new(RefCell::new('/' as i8));
);
pub type std_filesystem_path_format = u8;
pub const std_filesystem_path_format_native_format: std_filesystem_path_format = 0;
pub const std_filesystem_path_format_generic_format: std_filesystem_path_format = 1;
pub const std_filesystem_path_format_auto_format: std_filesystem_path_format = 2;
pub fn operator_div_139(
    __return: Ptr<std_filesystem_path>,
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    let result: Ptr<std_filesystem_path> = __return.clone();
    __return.write((*a.upgrade().deref()).clone());
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    std_filesystem_path::operator_div_assign(
        LvalueRef::bind((result).clone()),
        LvalueRef::bind((b).clone()),
    );
    _returned_result.release();
    return;
}
pub fn operator_eq_140(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) == 0;
}
pub fn operator_ne_141(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) != 0;
}
pub fn operator_lt_142(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) < 0;
}
pub fn operator_le_143(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) <= 0;
}
pub fn operator_gt_144(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) > 0;
}
pub fn operator_ge_145(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_filesystem_path::compare_58(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    }) >= 0;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct std_filesystem_path {
    #[offset(0)]
    #[byte_size(32)]
    pathname_: Vec<i8>,
}
impl std_filesystem_path {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, pathname_).write(vec![0]);
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_filesystem_path>) {
        let other = other.as_pointer();
        field!(this, pathname_)
            .write(field!(other, pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(other, pathname_).with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        s: RvalueRef<Vec<i8>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_pointer();
        field!(this, pathname_).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        field!(this, pathname_).write((*s.upgrade().deref()).clone());
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        s: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_99: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_99 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_146(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(s.as_pointer()),
                    LvalueRef::bind(__tmp_99.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_7(this: Ptr<Self>, mut s: Ptr<i8>, mut _a1: std_filesystem_path_format) {
        field!(this, pathname_).write({
            let mut __bytes = (s).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_8(this: Ptr<Self>, mut s: Ptr<i32>, mut _a1: std_filesystem_path_format) {
        {
            temporary!(__tmp_101: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_100: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_100, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_100.as_pointer(), (s ).clone() , LvalueRef::bind(temporary!(__tmp_101 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_100.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        {
            std_filesystem_path::__cpp2rust_encode(
                field_ptr!(this, pathname_),
                LvalueRef::bind((s).clone()),
            )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        s: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_103: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_102: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_102, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_4(__tmp_102.as_pointer(), LvalueRef::bind(s .as_pointer() ), LvalueRef::bind(temporary!(__tmp_103 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_102.as_pointer()),
                )
            }
        };
    }
    pub fn constructor_11(this: Ptr<Self>, mut s: Ptr<u16>, mut _a1: std_filesystem_path_format) {
        std_filesystem_path::constructor_13(
            this.clone(),
            {
                let __v: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_4(
                    __v.as_pointer(),
                    (s).clone(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_12(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        std_filesystem_path::constructor_13(
            this.clone(),
            {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind((s ).clone()) , )
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        s: std_basic_string_view_char16_t__std_char_traits_char16_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
            Rc::new(RefCell::new(s));
        field!(this, pathname_).write(vec![0]);
        object!(wide, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        {
            let mut i: usize = 0_usize;
            'loop_: while i
                < ({
                    std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                        LvalueRef::bind(s.as_pointer()),
                    )
                })
            {
                'for_body: {
                    let mut c: u32 = (({
                        std_basic_string_view_char16_t__std_char_traits_char16_t__::operator_index(
                            LvalueRef::bind(s.as_pointer()),
                            i,
                        )
                    })
                    .const_cast()
                    .read()) as u32;
                    if (c >= 55296_u32)
                        && (c < 56320_u32)
                        && ((i).wrapping_add(1_usize)
                            < ({
                                std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                                    LvalueRef::bind(s.as_pointer()),
                                )
                            }))
                    {
                        c = ( ( 65536_u32 ) . wrapping_add (     ( ( c ) . wrapping_sub ( 55296_u32 ) ) << 10     ) ) . wrapping_add (   (   ( ((  { std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(s .as_pointer() ) ,  *i .prefix_inc()  , ) }   ).const_cast().read()) as i32 ) - 56320   ) as u32   ) ;
                    }
                    ({
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(wide .as_pointer() ) ,   c as i32   , )
                    });
                }
                i.prefix_inc();
            }
        }
        {
            temporary!(__tmp_104: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                field!(this, pathname_).write(
                    (temporary!(__tmp_104, {
                        std_filesystem_path::__cpp2rust_encode(
                            __tmp_104.as_pointer(),
                            LvalueRef::bind(wide.as_pointer()),
                        )
                    }))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                );
            }
        };
    }
    pub fn constructor_14(this: Ptr<Self>, mut s: Ptr<u32>, mut _a1: std_filesystem_path_format) {
        std_filesystem_path::constructor_16(
            this.clone(),
            {
                let __v: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_4(
                    __v.as_pointer(),
                    (s).clone(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_15(
        this: Ptr<Self>,
        s: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.const_cast();
        std_filesystem_path::constructor_16(
            this.clone(),
            {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind((s ).clone()) , )
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub fn constructor_16(
        this: Ptr<Self>,
        s: std_basic_string_view_char32_t__std_char_traits_char32_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        let s: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
            Rc::new(RefCell::new(s));
        {
            temporary!(__tmp_106: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_105: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_105, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(__tmp_105.as_pointer(),   { std_basic_string_view_char32_t__std_char_traits_char32_t__::begin ( LvalueRef::bind(s .as_pointer() ) , ) }   ,   { std_basic_string_view_char32_t__std_char_traits_char32_t__::end ( LvalueRef::bind(s .as_pointer() ) , ) }   , LvalueRef::bind(temporary!(__tmp_106 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_filesystem_path::__cpp2rust_encode(
                    field_ptr!(this, pathname_),
                    LvalueRef::bind(__tmp_105.as_pointer()),
                )
            }
        };
    }
    pub fn operator_assign_20(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.as_pointer();
        {
            field!(this, pathname_).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_21(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        {
            field!(this, pathname_).write({ (*s.upgrade().deref()).clone() });
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_22(
        this: LvalueRef<Self>,
        mut s: Ptr<i8>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let __s = (s).to_c_bytes();
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_23(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.as_pointer();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_assign_20(
                    LvalueRef::bind((this).clone()),
                    RvalueRef::bind((s).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn assign_24(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_assign_21(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((s).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn assign_25(this: LvalueRef<Self>, mut s: Ptr<i8>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({ std_filesystem_path::operator_assign_22(LvalueRef::bind((this).clone()), s) })
                .as_pointer(),
        );
    }
    pub fn operator_div_assign(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        if ({ std_filesystem_path::is_absolute(LvalueRef::bind((p).clone())) })
            || ({ std_filesystem_path::empty(LvalueRef::bind(this.clone())) })
        {
            return LvalueRef::bind((assign!(*this = p)).as_pointer());
        }
        if { std_filesystem_path::has_filename(LvalueRef::bind(this.clone())) } {
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('/' as i8);
                (*__b0).push(0)
            });
        }
        {
            let mut __tmp_107 = { field!(p, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_107).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn append(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_div_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((p).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_add_assign_30(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        {
            let mut __tmp_108 = { field!(p, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_108).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_31(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s = s.const_cast();
        {
            let mut __tmp_109 = { (*s.upgrade().deref()).clone() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_109).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_32(
        this: LvalueRef<Self>,
        s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
        {
            basic_string_operator_PlusEqual_147(
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                LvalueRef::bind(s.as_pointer()),
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_33(
        this: LvalueRef<Self>,
        mut s: Ptr<i8>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let __s = (s).to_c_bytes();
            field!(this, pathname_).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_34(
        this: LvalueRef<Self>,
        mut c: i8,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let mut __tmp_110 = { c };
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push(__tmp_110);
                (*__b0).push(0)
            })
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn concat(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let p = p.const_cast();
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_add_assign_30(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((p).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, pathname_).with_mut(|__b0| {
            (*__b0).clear();
            (*__b0).push(0)
        });
    }
    pub fn make_preferred(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn remove_filename(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        {
            let mut __tmp_111 =
                { { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) } };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(__tmp_111, usize::MAX, &[]));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_filename(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let replacement = replacement.const_cast();
        {
            std_filesystem_path::remove_filename(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind(
            ({
                std_filesystem_path::operator_div_assign(
                    LvalueRef::bind((this).clone()),
                    LvalueRef::bind((replacement).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn replace_extension(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let replacement = replacement.const_cast();
        let mut position: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        if position != usize::MAX {
            {
                field!(this, pathname_)
                    .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(position, usize::MAX, &[]));
            };
        }
        if (!({ std_filesystem_path::empty(LvalueRef::bind((replacement).clone())) }))
            && (((vec_elem!(replacement, pathname_, 0_usize).read()) as i32)
                != (('.' as i8) as i32))
        {
            field!(this, pathname_).with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('.' as i8);
                (*__b0).push(0)
            });
        }
        {
            let mut __tmp_112 = { field!(replacement, pathname_).cloned() };
            field!(this, pathname_)
                .with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_112).chars()));
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_filesystem_path>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            basic_string_swap_148(
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
                LvalueRef::bind(field_ref!(other, pathname_).as_pointer()),
            )
        };
    }
    pub fn native(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, pathname_).as_pointer());
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(this, pathname_).decay();
    }
    pub fn to_Veci8(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn generic_string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_113: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));field!( temporary!(__tmp_113,   { std_filesystem_path::generic ( LvalueRef::bind(this.clone()) , __tmp_113.as_pointer() , ) }   )  , pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) } ) ;
        return;
    }
    pub fn wstring(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) {
        let this = this.const_cast();
        {
            std_filesystem_path::__cpp2rust_decode(
                __return.clone(),
                LvalueRef::bind(field_ref!(this, pathname_).as_pointer()),
            )
        };
        return;
    }
    pub fn generic_wstring(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_114: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_path::wstring(
                    LvalueRef::bind(temporary!(__tmp_114, {
                        std_filesystem_path::generic(
                            LvalueRef::bind(this.clone()),
                            __tmp_114.as_pointer(),
                        )
                    })),
                    __return.clone(),
                )
            }
        };
        return;
    }
    pub fn u16string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.const_cast();
        let result: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        > = __return.clone();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1(__return.clone()) ;
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            temporary!(__tmp_115: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __range2: Ptr<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            > = temporary!(__tmp_115, {
                std_filesystem_path::wstring(LvalueRef::bind(this.clone()), __tmp_115.as_pointer())
            });
            let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind((__range2 ).clone()) , )
            }));
            let __end2: Value<Ptr<i32>> = Rc::new(RefCell::new({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind((__range2).clone()),
                )
            }));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let mut c: i32 = (*__begin2.borrow()).read();
                let mut code: u32 = c as u32;
                if code >= 65536_u32 {
                    code = { (code).wrapping_sub(65536_u32) };
                    {
                        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind((result ).clone()) ,   ( ( 55296_u32 ) . wrapping_add (     code >> 10     ) ) as u16   , )
                    };
                    code = (56320_u32).wrapping_add(code & 1023_u32);
                }
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind((result ).clone()) ,   code as u16   , )
                });
            }
        }
        _returned_result.release();
        return;
    }
    pub fn generic_u16string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_116: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_path::u16string(
                    LvalueRef::bind(temporary!(__tmp_116, {
                        std_filesystem_path::generic(
                            LvalueRef::bind(this.clone()),
                            __tmp_116.as_pointer(),
                        )
                    })),
                    __return.clone(),
                )
            }
        };
        return;
    }
    pub fn u32string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = this.const_cast();
        object!(
            wide,
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            |wide| ({ std_filesystem_path::wstring(LvalueRef::bind(this.clone()), wide.clone(),) })
        );
        {
            temporary!(__tmp_117: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(__return.clone(),   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(wide .as_pointer() ) , ) }   ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(wide .as_pointer() ) , ) }   , LvalueRef::bind(temporary!(__tmp_117 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
    }
    pub fn generic_u32string(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = this.const_cast();
        {
            temporary!(__tmp_118: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_path::u32string(
                    LvalueRef::bind(temporary!(__tmp_118, {
                        std_filesystem_path::generic(
                            LvalueRef::bind(this.clone()),
                            __tmp_118.as_pointer(),
                        )
                    })),
                    __return.clone(),
                )
            }
        };
        return;
    }
    pub fn u8string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(((*this.upgrade().deref()).pathname_).clone());
        return;
    }
    pub fn generic_u8string(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_119: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));field!( temporary!(__tmp_119,   { std_filesystem_path::generic ( LvalueRef::bind(this.clone()) , __tmp_119.as_pointer() , ) }   )  , pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) } ) ;
        return;
    }
    pub fn compare_59(this: LvalueRef<Const<Self>>, s: LvalueRef<Const<Vec<i8>>>) -> i32 {
        let this = this.const_cast();
        let s = s.const_cast();
        return {
            temporary!(__tmp_120: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_120,
                    std_filesystem_path::constructor_5(
                        __tmp_120.as_pointer(),
                        LvalueRef::bind((s).clone()),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_120.as_pointer()),
                )
            }
        };
    }
    pub fn compare_60(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        return {
            temporary!(__tmp_121: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_121,
                    std_filesystem_path::constructor_6(
                        __tmp_121.as_pointer(),
                        (s).clone(),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_121.as_pointer()),
                )
            }
        };
    }
    pub fn compare_61(this: LvalueRef<Const<Self>>, mut s: Ptr<i8>) -> i32 {
        let this = this.const_cast();
        return {
            temporary!(__tmp_122: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = this.clone();
                temporary!(
                    __tmp_122,
                    std_filesystem_path::constructor_7(
                        __tmp_122.as_pointer(),
                        (s).clone(),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(__tmp_122.as_pointer()),
                )
            }
        };
    }
    pub fn root_name(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        std_filesystem_path::constructor_1(__return.clone());
        return;
    }
    pub fn root_directory(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) } {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"/"),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_1(__return.clone());
        };
        return;
    }
    pub fn root_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            std_filesystem_path::root_directory(LvalueRef::bind(this.clone()), __return.clone())
        };
        return;
    }
    pub fn relative_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_123: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_123 = Rc::new(RefCell::new({
                        let mut __tmp_124 = {
                            {
                                std_filesystem_path::relative_position(LvalueRef::bind(
                                    this.clone(),
                                ))
                            }
                        };
                        let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(__tmp_124)
                            ..::std::cmp::min(
                                (__tmp_124).saturating_add(usize::MAX),
                                ((*this.upgrade().deref()).pathname_)
                                    .len()
                                    .saturating_sub(1),
                            )]
                            .to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }))
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn parent_path(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if !({ std_filesystem_path::has_relative_path(LvalueRef::bind(this.clone())) }) {
            __return.write((*this.upgrade().deref()).clone());
            return;
        }
        let mut end: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        'loop_: while (end > 0_usize)
            && (((vec_elem!(this, pathname_, (end).wrapping_sub(1_usize)).read()) as i32)
                == (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        {
            temporary!(__tmp_125: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if (end == 0_usize)
                && ({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) })
            {
                std_filesystem_path::constructor_7(
                    __return.clone(),
                    Ptr::<i8>::from_string_literal(b"/"),
                    std_filesystem_path_format_auto_format,
                );
            } else {
                std_filesystem_path::constructor_4(
                    __return.clone(),
                    RvalueRef::bind(temporary!(
                        __tmp_125 = Rc::new(RefCell::new({
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(0_usize)
                                ..::std::cmp::min(
                                    (0_usize).saturating_add(end),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }))
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub fn filename(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        {
            temporary!(__tmp_126: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_126 = Rc::new(RefCell::new({
                        let mut __tmp_127 = {
                            {
                                std_filesystem_path::filename_position(LvalueRef::bind(
                                    this.clone(),
                                ))
                            }
                        };
                        let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(__tmp_127)
                            ..::std::cmp::min(
                                (__tmp_127).saturating_add(usize::MAX),
                                ((*this.upgrade().deref()).pathname_)
                                    .len()
                                    .saturating_sub(1),
                            )]
                            .to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }))
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn stem(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        let mut end: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        {
            temporary!(__tmp_128: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_filesystem_path::constructor_4(
                __return.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_128 = Rc::new(RefCell::new(if end == usize::MAX {
                        {
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    } else {
                        {
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(start)
                                ..::std::cmp::min(
                                    (start).saturating_add((end).wrapping_sub(start)),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    }))
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub fn extension(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) };
        {
            temporary!(__tmp_129: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if start == usize::MAX {
                std_filesystem_path::constructor_1(__return.clone());
            } else {
                std_filesystem_path::constructor_4(
                    __return.clone(),
                    RvalueRef::bind(temporary!(
                        __tmp_129 = Rc::new(RefCell::new({
                            let mut __tmp1 = ((*this.upgrade().deref()).pathname_)[(start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this.upgrade().deref()).pathname_)
                                        .len()
                                        .saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }))
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((*this.upgrade().deref()).pathname_).len() <= 1;
    }
    pub fn has_root_name(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn has_root_directory(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (!(((*this.upgrade().deref()).pathname_).len() <= 1))
            && (((vec_elem!(this, pathname_, 0_usize).read()) as i32) == (('/' as i8) as i32));
    }
    pub fn has_root_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
    }
    pub fn has_relative_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::relative_position(LvalueRef::bind(this.clone())) })
            != (((*this.upgrade().deref()).pathname_).len() - 1);
    }
    pub fn has_parent_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            temporary!(__tmp_130: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                std_filesystem_path::empty(LvalueRef::bind(temporary!(__tmp_130, {
                    std_filesystem_path::parent_path(
                        LvalueRef::bind(this.clone()),
                        __tmp_130.as_pointer(),
                    )
                })))
            })
        };
    }
    pub fn has_filename(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) })
            != (((*this.upgrade().deref()).pathname_).len() - 1);
    }
    pub fn has_stem(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_filename(LvalueRef::bind(this.clone())) };
    }
    pub fn has_extension(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_path::extension_position(LvalueRef::bind(this.clone())) })
            != usize::MAX;
    }
    pub fn is_absolute(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
    }
    pub fn is_relative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) });
    }
    pub fn lexically_proximate(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_filesystem_path>,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.const_cast();
        let base = base.const_cast();
        object!(result, std_filesystem_path, |result| ({
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(this.clone()),
                result.clone(),
                LvalueRef::bind((base).clone()),
            )
        }));
        __return.write(
            if { std_filesystem_path::empty(LvalueRef::bind(result.as_pointer())) } {
                (*this.upgrade().deref()).clone()
            } else {
                (*result.borrow()).clone()
            },
        );
        return;
    }
    pub fn __cpp2rust_quoted(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(
            vec!['\"' as i8; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        ));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (((*this.upgrade().deref()).pathname_).len() - 1) {
                'for_body: {
                    if (((vec_elem!(this, pathname_, i).read()) as i32) == (('\"' as i8) as i32))
                        || (((vec_elem!(this, pathname_, i).read()) as i32)
                            == (('\\' as i8) as i32))
                    {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push('\\' as i8);
                            (*__b0).push(0)
                        });
                    }
                    {
                        let mut __tmp_131 = { vec_elem!(this, pathname_, i).read() };
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(__tmp_131);
                            (*__b0).push(0)
                        })
                    };
                }
                i.prefix_inc();
            }
        }
        result.with_mut(|__b0| {
            (*__b0).pop();
            (*__b0).push('\"' as i8);
            (*__b0).push(0)
        });
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    fn filename_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut separator: usize =
            ((*this.upgrade().deref()).pathname_).rfind_chars(&['/' as i8], usize::MAX);
        return if separator == usize::MAX {
            0_usize
        } else {
            (separator).wrapping_add(1_usize)
        };
    }
    fn extension_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut start: usize =
            { std_filesystem_path::filename_position(LvalueRef::bind(this.clone())) };
        let mut dot: usize =
            ((*this.upgrade().deref()).pathname_).rfind_chars(&['.' as i8], usize::MAX);
        if (dot == usize::MAX)
            || (dot <= start)
            || ((dot == (start).wrapping_add(1_usize))
                && (((vec_elem!(this, pathname_, start).read()) as i32) == (('.' as i8) as i32))
                && ((dot).wrapping_add(1_usize)
                    == (((*this.upgrade().deref()).pathname_).len() - 1)))
        {
            return usize::MAX;
        }
        return dot;
    }
    fn relative_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut position: usize = 0_usize;
        'loop_: while (position < (((*this.upgrade().deref()).pathname_).len() - 1))
            && (((vec_elem!(this, pathname_, position).read()) as i32) == (('/' as i8) as i32))
        {
            position.prefix_inc();
        }
        return position;
    }
    fn __cpp2rust_encode(
        __return: Ptr<Vec<i8>>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let s = s.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while { i }
                < {
                    {
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind((s ).clone()) , )
                    }
                }
            {
                'for_body: {
                    let mut c : u32 =   ((  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind((s ).clone()) , i , ) }   ).const_cast().read()) as u32   ;
                    if c < 128_u32 {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push(c as i8);
                            (*__b0).push(0)
                        });
                        break 'for_body;
                    }
                    if c < 2048_u32 {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push((192_u32 | (c >> 6)) as i8);
                            (*__b0).push(0)
                        });
                    } else {
                        if c < 65536_u32 {
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((224_u32 | (c >> 12)) as i8);
                                (*__b0).push(0)
                            });
                        } else {
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((240_u32 | (c >> 18)) as i8);
                                (*__b0).push(0)
                            });
                            result.with_mut(|__b0| {
                                (*__b0).pop();
                                (*__b0).push((128_u32 | ((c >> 12) & 63_u32)) as i8);
                                (*__b0).push(0)
                            });
                        }
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push((128_u32 | ((c >> 6) & 63_u32)) as i8);
                            (*__b0).push(0)
                        });
                    }
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push((128_u32 | (c & 63_u32)) as i8);
                        (*__b0).push(0)
                    });
                }
                i.prefix_inc();
            }
        }
        __return.write((*result.borrow_mut()).take_chars());
        return;
    }
    fn generic(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        let result: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let __begin2: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                RandomAccessIterator::Vec(field_ref!(this, pathname_).decay()),
            ));
            let __end2: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
                RandomAccessIterator::Vec((field_ref!(this, pathname_).decay()).to_last()),
            ));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let mut c: i8 =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .const_cast()
                        .read();
                if ((c as i32) != (('/' as i8) as i32))
                    || ((*result.borrow()).len() <= 1)
                    || ((({
                        let __n = (*result.borrow()).len() - 2;
                        result.decay().offset((__n) as isize)
                    }
                    .read()) as i32)
                        != (('/' as i8) as i32))
                {
                    result.with_mut(|__b0| {
                        (*__b0).pop();
                        (*__b0).push(c);
                        (*__b0).push(0)
                    });
                }
            }
        }
        std_filesystem_path::constructor_5(
            __return.clone(),
            LvalueRef::bind(result.as_pointer()),
            std_filesystem_path_format_auto_format,
        );
        return;
    }
}
impl MoveAssignable for std_filesystem_path {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_filesystem_path>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                field!(this, pathname_)
                    .write(field!(other, pathname_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            };
            field!(other, pathname_).with_mut(|__b0| {
                (*__b0).clear();
                (*__b0).push(0)
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_149(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, path_).cloned() } == { field!(b, path_).cloned() })
        && ({ field!(a, position_).read() } == { field!(b, position_).read() });
}
pub fn operator_ne_150(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_149(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std_filesystem_path_iterator {
    #[offset(0)]
    #[byte_size(8)]
    path_: Ptr<std_filesystem_path>,
    #[offset(8)]
    position_: usize,
    #[offset(16)]
    #[byte_size(32)]
    element_: std_filesystem_path,
}
impl std_filesystem_path_iterator {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, path_).write(Ptr::<std_filesystem_path>::null());
        field!(this, position_).write(0_usize);
        std_filesystem_path::constructor_1(field_ptr!(this, element_));
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<std_filesystem_path>, mut position: usize) {
        field!(this, path_).write((p).clone());
        field!(this, position_).write(position);
        std_filesystem_path::constructor_1(field_ptr!(this, element_));
        {
            std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
        };
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, element_));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<std_filesystem_path> {
        let this = this.const_cast();
        return field_ptr!(this, element_);
    }
    pub fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        let mut size: usize = (*s.upgrade().deref()).len() - 1;
        if (field!(this, position_).read() < size)
            && (((index!(s, field!(this, position_).read()).read()) as i32) != (('/' as i8) as i32))
        {
            field!(this, position_).write({
                (*s.upgrade().deref()).find_chars(&['/' as i8], field!(this, position_).read())
            });
            if field!(this, position_).read() == usize::MAX {
                field!(this, position_).write((size).wrapping_add(1_usize));
            } else {
                {
                    std_filesystem_path_iterator::skip_separators(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((s).clone()),
                    )
                };
            }
        } else if field!(this, position_).read() < size {
            {
                std_filesystem_path_iterator::skip_separators(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((s).clone()),
                )
            };
            if field!(this, position_).read() == size {
                field!(this, position_).write((size).wrapping_add(1_usize));
            }
        } else {
            field!(this, position_).write((size).wrapping_add(1_usize));
        }
        ({ std_filesystem_path_iterator::load(LvalueRef::bind(this.clone())) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_6(
        this: LvalueRef<Self>,
        __return: Ptr<std_filesystem_path_iterator>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_filesystem_path_iterator> = __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind((this).clone()));
        _returned_old.release();
        return;
    }
    pub fn operator_dec_7(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        let mut end: usize = field!(this, position_).read();
        if ({ end } > { (*s.upgrade().deref()).len() - 1 }) {
            end = (*s.upgrade().deref()).len() - 1;
            if (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) == (('/' as i8) as i32))
                && ({
                    std_filesystem_path::has_relative_path(LvalueRef::bind(
                        field!(this, path_).cloned(),
                    ))
                })
            {
                field!(this, position_).write(end);
                {
                    std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
                };
                return LvalueRef::bind((this).clone());
            }
        }
        'loop_: while (end > 0_usize)
            && (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) == (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        'loop_: while (end > 0_usize)
            && (((index!(s, (end).wrapping_sub(1_usize)).read()) as i32) != (('/' as i8) as i32))
        {
            end.prefix_dec();
        }
        field!(this, position_).write(end);
        {
            std_filesystem_path_iterator::load(LvalueRef::bind(this.clone()))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_dec_8(
        this: LvalueRef<Self>,
        __return: Ptr<std_filesystem_path_iterator>,
        mut _a0: i32,
    ) {
        let this = this.as_pointer();
        let old: Ptr<std_filesystem_path_iterator> = __return.clone();
        __return.write((*this.upgrade().deref()).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind((this).clone()));
        _returned_old.release();
        return;
    }
    fn skip_separators(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let s = s.const_cast();
        'loop_: while ({ field!(this, position_).read() } < { (*s.upgrade().deref()).len() - 1 })
            && (((index!(s, field!(this, position_).read()).read()) as i32) == (('/' as i8) as i32))
        {
            field!(this, position_).with_mut(|__v| {
                __v.prefix_inc();
            });
        }
    }
    fn load(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let s: Ptr<Vec<i8>> =
            ({ std_filesystem_path::native(LvalueRef::bind(field!(this, path_).cloned())) })
                .const_cast();
        if { field!(this, position_).read() } >= { (*s.upgrade().deref()).len() - 1 } {
            {
                std_filesystem_path::clear(LvalueRef::bind(field_ptr!(this, element_)))
            };
        } else if ((index!(s, field!(this, position_).read()).read()) as i32)
            == (('/' as i8) as i32)
        {
            std_filesystem_path::operator_assign_22(
                LvalueRef::bind(field_ptr!(this, element_)),
                Ptr::<i8>::from_string_literal(b"/"),
            );
        } else {
            let mut end: usize =
                (*s.upgrade().deref()).find_chars(&['/' as i8], field!(this, position_).read());
            if end == usize::MAX {
                end = (*s.upgrade().deref()).len() - 1;
            }
            {
                temporary!(__tmp_132: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_132 = Rc::new(RefCell::new({
                            let mut __tmp_133 = { field!(this, position_).read() };
                            let mut __tmp1 = (*s.upgrade().deref())[(__tmp_133)
                                ..::std::cmp::min(
                                    (__tmp_133).saturating_add(
                                        (end).wrapping_sub(field!(this, position_).read()),
                                    ),
                                    (*s.upgrade().deref()).len().saturating_sub(1),
                                )]
                                .to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }))
                    );
                    std_filesystem_path::operator_assign_20(
                        LvalueRef::bind(field_ptr!(this, element_)),
                        RvalueRef::bind(__tmp_132.as_pointer()),
                    )
                }
            };
        }
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_filesystem_path_iterator>) {
        let _a0 = _a0.as_pointer();
        field!(this, path_).write({ (*_a0.upgrade().deref()).path_.clone() });
        field!(this, position_).write({ (*_a0.upgrade().deref()).position_ });
        std_filesystem_path::constructor_3(
            field_ptr!(this, element_),
            RvalueRef::bind(field_ptr!(_a0, element_)),
        );
    }
}
impl IteratorTraits for std_filesystem_path_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = Ptr<std_filesystem_path>;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std_filesystem_path {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path_iterator>) {
        let this = this.const_cast();
        std_filesystem_path_iterator::constructor_2(
            __return.clone(),
            (this).clone(),
            if { std_filesystem_path::empty(LvalueRef::bind(this.clone())) } {
                1
            } else {
                0
            } as usize,
        );
        return;
    }
}
impl std_filesystem_path {
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path_iterator>) {
        let this = this.const_cast();
        std_filesystem_path_iterator::constructor_2(__return.clone(), (this).clone(), {
            (((*this.upgrade().deref()).pathname_).len() - 1).wrapping_add(1_usize)
        });
        return;
    }
}
impl std_filesystem_path {
    pub fn compare_58(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> i32 {
        let this = this.const_cast();
        let p = p.const_cast();
        if { ({ std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) }) as i32 }
            != {
                ({ std_filesystem_path::has_root_directory(LvalueRef::bind((p).clone())) }) as i32
            }
        {
            return if { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) } {
                1
            } else {
                -1_i32
            };
        }
        object!(a, std_filesystem_path_iterator, |a| ({
            std_filesystem_path::begin(LvalueRef::bind(this.clone()), a.clone())
        }));
        object!(b, std_filesystem_path_iterator, |b| ({
            std_filesystem_path::begin(LvalueRef::bind((p).clone()), b.clone())
        }));
        object!(a_end, std_filesystem_path_iterator, |a_end| ({
            std_filesystem_path::end(LvalueRef::bind(this.clone()), a_end.clone())
        }));
        object!(b_end, std_filesystem_path_iterator, |b_end| ({
            std_filesystem_path::end(LvalueRef::bind((p).clone()), b_end.clone())
        }));
        'loop_: while ({
            operator_ne_150(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_ne_150(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) {
            let mut order: i32 = (*({
                std_filesystem_path::native(LvalueRef::bind({
                    std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(a.as_pointer()))
                }))
            })
            .const_cast()
            .upgrade()
            .deref())
            .compare_chars(
                (*({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast()
                .upgrade()
                .deref())
                .chars(),
            ) as i32;
            if order != 0 {
                return order;
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        return if {
            operator_ne_150(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        } {
            1
        } else {
            if {
                operator_ne_150(
                    LvalueRef::bind(b.as_pointer()),
                    LvalueRef::bind(b_end.as_pointer()),
                )
            } {
                -1_i32
            } else {
                0
            }
        };
    }
}
impl std_filesystem_path {
    pub fn lexically_normal(this: LvalueRef<Const<Self>>, __return: Ptr<std_filesystem_path>) {
        let this = this.const_cast();
        if { std_filesystem_path::empty(LvalueRef::bind(this.clone())) } {
            std_filesystem_path::constructor_1(__return.clone());
            return;
        }
        let mut absolute: bool =
            { std_filesystem_path::has_root_directory(LvalueRef::bind(this.clone())) };
        object!(mut names, CxxVector<Vec<i8>>, |names| CxxVector::construct(
            names,
            ()
        ));
        let mut is_directory: bool = false;
        {
            object!(it, std_filesystem_path_iterator, |it| ({
                std_filesystem_path::begin(LvalueRef::bind(this.clone()), it.clone())
            }));
            'loop_: while {
                temporary!(__tmp_134: Value<std_filesystem_path_iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_134, {
                        std_filesystem_path::end(
                            LvalueRef::bind(this.clone()),
                            __tmp_134.as_pointer(),
                        )
                    });
                    operator_ne_150(
                        LvalueRef::bind(it.as_pointer()),
                        LvalueRef::bind(__tmp_134.as_pointer()),
                    )
                }
            } {
                'for_body: {
                    let name: Ptr<Vec<i8>> = ({
                        std_filesystem_path::native(LvalueRef::bind({
                            std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                                it.as_pointer(),
                            ))
                        }))
                    })
                    .const_cast();
                    if (Ptr::<i8>::from_string_literal(b"/")).with_c_str(|__s| {
                        (*name.upgrade().deref())
                            [..(*name.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }) {
                        break 'for_body;
                    }
                    if ((*name.upgrade().deref()).len() <= 1)
                        || ((Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                            (*name.upgrade().deref())
                                [..(*name.upgrade().deref()).len().saturating_sub(1)]
                                == *__s
                        }))
                    {
                        is_directory = true;
                    } else if (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                        (*name.upgrade().deref())
                            [..(*name.upgrade().deref()).len().saturating_sub(1)]
                            != *__s
                    }) {
                        CxxVector::push_back(&mut names, ((name).clone()).bind_lvalue_const());
                        is_directory = false;
                    } else if (!((names).empty()))
                        && (match ((names).back(),) {
                            (__tmp_135,) => {
                                (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                                    (*__tmp_135.upgrade().deref())
                                        [..(*__tmp_135.upgrade().deref()).len().saturating_sub(1)]
                                        != *__s
                                })
                            }
                        })
                    {
                        CxxVector::pop_back(&mut names);
                        is_directory = true;
                    } else if !(absolute) {
                        CxxVector::push_back(&mut names, ((name).clone()).bind_lvalue_const());
                        is_directory = false;
                    }
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(it.as_pointer()));
            }
        }
        let result: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (if absolute {
                Ptr::<i8>::from_string_literal(b"/")
            } else {
                Ptr::<i8>::from_string_literal(b"")
            })
            .to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_result = DestroyGuard::new(&result);
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (names).size() {
                'for_body: {
                    if i > 0_usize {
                        result.with_mut(|__b0| {
                            (*__b0).pop();
                            (*__b0).push('/' as i8);
                            (*__b0).push(0)
                        });
                    }
                    {
                        let mut __tmp_136 = { (*(names).element(i).upgrade().deref()).clone() };
                        (*result.borrow_mut()).append_chars((__tmp_136).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        if (is_directory)
            && (!((names).empty()))
            && (match ((names).back(),) {
                (__tmp_137,) => (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                    (*__tmp_137.upgrade().deref())
                        [..(*__tmp_137.upgrade().deref()).len().saturating_sub(1)]
                        != *__s
                }),
            })
        {
            result.with_mut(|__b0| {
                (*__b0).pop();
                (*__b0).push('/' as i8);
                (*__b0).push(0)
            });
        }
        if (*result.borrow()).len() <= 1 {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_5(
                __return.clone(),
                LvalueRef::bind(result.as_pointer()),
                std_filesystem_path_format_auto_format,
            );
        };
        return;
    }
}
impl std_filesystem_path {
    pub fn lexically_relative(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_filesystem_path>,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.const_cast();
        let base = base.const_cast();
        if { ({ std_filesystem_path::is_absolute(LvalueRef::bind(this.clone())) }) as i32 } != {
            ({ std_filesystem_path::is_absolute(LvalueRef::bind((base).clone())) }) as i32
        } {
            std_filesystem_path::constructor_1(__return.clone());
            return;
        }
        object!(a, std_filesystem_path_iterator, |a| ({
            std_filesystem_path::begin(LvalueRef::bind(this.clone()), a.clone())
        }));
        object!(b, std_filesystem_path_iterator, |b| ({
            std_filesystem_path::begin(LvalueRef::bind((base).clone()), b.clone())
        }));
        object!(a_end, std_filesystem_path_iterator, |a_end| ({
            std_filesystem_path::end(LvalueRef::bind(this.clone()), a_end.clone())
        }));
        object!(b_end, std_filesystem_path_iterator, |b_end| ({
            std_filesystem_path::end(LvalueRef::bind((base).clone()), b_end.clone())
        }));
        'loop_: while ({
            operator_ne_150(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_ne_150(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) && ({
            operator_eq_140(
                LvalueRef::bind(
                    ({
                        std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                            a.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
                LvalueRef::bind(
                    ({
                        std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
            )
        }) {
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        if ({
            operator_eq_149(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(a_end.as_pointer()),
            )
        }) && ({
            operator_eq_149(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        }) {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let mut depth: i32 = 0;
        'loop_: while {
            operator_ne_150(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(b_end.as_pointer()),
            )
        } {
            'for_body: {
                if match (({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast(),)
                {
                    (__tmp_138,) => (Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                        (*__tmp_138.upgrade().deref())
                            [..(*__tmp_138.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    }),
                } {
                    depth.prefix_dec();
                } else if (!({
                    std_filesystem_path::empty(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })) && (match (({
                    std_filesystem_path::native(LvalueRef::bind({
                        std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                            b.as_pointer(),
                        ))
                    }))
                })
                .const_cast(),)
                {
                    (__tmp_139,) => (Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                        (*__tmp_139.upgrade().deref())
                            [..(*__tmp_139.upgrade().deref()).len().saturating_sub(1)]
                            != *__s
                    }),
                }) {
                    depth.prefix_inc();
                }
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(b.as_pointer()));
        }
        if (depth == 0)
            && (({
                operator_eq_149(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(a_end.as_pointer()),
                )
            }) || ({
                std_filesystem_path::empty(LvalueRef::bind({
                    std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(a.as_pointer()))
                }))
            }))
        {
            std_filesystem_path::constructor_7(
                __return.clone(),
                Ptr::<i8>::from_string_literal(b"."),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let result: Ptr<std_filesystem_path> = __return.clone();
        std_filesystem_path::constructor_1(__return.clone());
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        if depth >= 0 {
            'loop_: while depth > 0 {
                'for_body: {
                    {
                        temporary!(__tmp_140: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_140,
                                std_filesystem_path::constructor_7(
                                    __tmp_140.as_pointer(),
                                    Ptr::<i8>::from_string_literal(b".."),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_filesystem_path::operator_div_assign(
                                LvalueRef::bind((result).clone()),
                                LvalueRef::bind(__tmp_140.as_pointer()),
                            )
                        }
                    };
                }
                depth.prefix_dec();
            }
            'loop_: while {
                operator_ne_150(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(a_end.as_pointer()),
                )
            } {
                'for_body: {
                    std_filesystem_path::operator_div_assign(
                        LvalueRef::bind((result).clone()),
                        LvalueRef::bind(
                            ({
                                std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                    a.as_pointer(),
                                ))
                            })
                            .const_cast(),
                        ),
                    );
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(a.as_pointer()));
            }
        }
        _returned_result.release();
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(96)]
pub struct std_filesystem_filesystem_error___state {
    #[offset(0)]
    #[byte_size(32)]
    pub path1: std_filesystem_path,
    #[offset(32)]
    #[byte_size(32)]
    pub path2: std_filesystem_path,
    #[offset(64)]
    #[byte_size(32)]
    pub what: Vec<i8>,
}
impl std_filesystem_filesystem_error___state {
    pub fn constructor_1(
        this: Ptr<Self>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        text: LvalueRef<Const<Vec<i8>>>,
    ) {
        let p1 = p1.const_cast();
        let p2 = p2.const_cast();
        let text = text.const_cast();
        field!(this, path1).write((*p1.upgrade().deref()).clone());
        field!(this, path2).write((*p2.upgrade().deref()).clone());
        field!(this, what).write((*text.upgrade().deref()).clone());
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_filesystem_filesystem_error___state>) {
        let _a0 = _a0.as_pointer();
        std_filesystem_path::constructor_3(
            field_ptr!(this, path1),
            RvalueRef::bind(field_ptr!(_a0, path1)),
        );
        std_filesystem_path::constructor_3(
            field_ptr!(this, path2),
            RvalueRef::bind(field_ptr!(_a0, path2)),
        );
        field!(this, what).write(field!(_a0, what).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(72)]
pub struct std_filesystem_filesystem_error {
    #[offset(0)]
    #[byte_size(56)]
    pub __base: std_system_error,
    #[offset(56)]
    #[byte_size(16)]
    state_: std_shared_ptr_const_std_filesystem_filesystem_error___state_,
}
impl std_filesystem_filesystem_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_filesystem_filesystem_error>(
            c"NSt10filesystem16filesystem_errorE",
        ),
        __cast: |__this, __type| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                    std_filesystem_filesystem_error,
                    __base
                ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std_filesystem_filesystem_error>() {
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
                .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                    std_filesystem_filesystem_error,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this)
                .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                    std_filesystem_filesystem_error,
                    __base
                ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| {
            std_filesystem_filesystem_error::what(LvalueRef::bind(
                (__this.const_cast())
                    .derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
                    .derived_ptr::<std_system_error>(offset_of_field!(std_system_error, __base))
                    .derived_ptr::<std_filesystem_filesystem_error>(offset_of_field!(
                        std_filesystem_filesystem_error,
                        __base
                    )),
            ))
        },
    };
    pub fn what_virtual(this: LvalueRef<Const<std_filesystem_filesystem_error>>) -> Ptr<i8> {
        std_exception::what_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| {
            field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base)
        })))
    }
}
impl std_filesystem_filesystem_error {
    fn delete_virtual(__p: Ptr<std_filesystem_filesystem_error>) {
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    fn destroy_virtual(this: LvalueRef<std_filesystem_filesystem_error>) {
        let __p = this.as_pointer();
        let __p = (__p)
            .map_non_null(|__p| field_ptr!(field_ptr!(field_ptr!(__p, __base), __base), __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    pub fn constructor_1(this: Ptr<Self>, what: LvalueRef<Const<Vec<i8>>>, mut ec: std_error_code) {
        let what = what.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            (ec).clone(),
            LvalueRef::bind((what).clone()),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_142: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_143: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_144: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_141: Value<std_shared_ptr_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                field_ptr!(this, state_),
                RvalueRef::bind(temporary!(__tmp_141, {
                    temporary!(
                        __tmp_142,
                        std_filesystem_path::constructor_1(__tmp_142.as_pointer())
                    );
                    temporary!(
                        __tmp_143,
                        std_filesystem_path::constructor_1(__tmp_143.as_pointer())
                    );
                    temporary!(
                        __tmp_144 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"filesystem error: "))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            };
                            __tmp2.pop();
                            ({
                                std_runtime_error::what(LvalueRef::bind(field_ptr!(
                                    field_ptr!(this, __base),
                                    __base
                                )))
                            })
                            .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    );
                    make_shared_29(
                        __tmp_141.as_pointer(),
                        RvalueRef::bind(__tmp_142.as_pointer()),
                        RvalueRef::bind(__tmp_143.as_pointer()),
                        RvalueRef::bind(__tmp_144.as_pointer()),
                    )
                })),
            )
        };
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        what: LvalueRef<Const<Vec<i8>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.const_cast();
        let p1 = p1.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            (ec).clone(),
            LvalueRef::bind((what).clone()),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_146: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_147: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_145: Value<std_shared_ptr_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                field_ptr!(this, state_),
                RvalueRef::bind(temporary!(__tmp_145, {
                    temporary!(
                        __tmp_146,
                        std_filesystem_path::constructor_1(__tmp_146.as_pointer())
                    );
                    temporary!(
                        __tmp_147 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __tmp2 = {
                                            let mut __bytes = (Ptr::<i8>::from_string_literal(
                                                b"filesystem error: ",
                                            ))
                                            .to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        };
                                        __tmp2.pop();
                                        ({
                                            std_runtime_error::what(LvalueRef::bind(field_ptr!(
                                                field_ptr!(this, __base),
                                                __base
                                            )))
                                        })
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                        __tmp2.push(0);
                                        __tmp2
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(b" ["))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*({
                                        std_filesystem_path::native(LvalueRef::bind((p1).clone()))
                                    })
                                    .const_cast()
                                    .upgrade()
                                    .deref())
                                    .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            (Ptr::<i8>::from_string_literal(b"]"))
                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    );
                    make_shared_30(
                        __tmp_145.as_pointer(),
                        LvalueRef::bind((p1).clone()),
                        RvalueRef::bind(__tmp_146.as_pointer()),
                        RvalueRef::bind(__tmp_147.as_pointer()),
                    )
                })),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        what: LvalueRef<Const<Vec<i8>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.const_cast();
        let p1 = p1.const_cast();
        let p2 = p2.const_cast();
        std_system_error::constructor_2(
            field_ptr!(this, __base),
            (ec).clone(),
            LvalueRef::bind((what).clone()),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_149: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_148: Value<std_shared_ptr_std_filesystem_filesystem_error___state_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                field_ptr!(this, state_),
                RvalueRef::bind(temporary!(__tmp_148, {
                    temporary!(
                        __tmp_149 = Rc::new(RefCell::new({
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = {
                                            let mut __tmp2 = {
                                                let mut __tmp2 = {
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(
                                                            b"filesystem error: ",
                                                        ))
                                                        .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                };
                                                __tmp2.pop();
                                                ({
                                                    std_runtime_error::what(LvalueRef::bind(
                                                        field_ptr!(
                                                            field_ptr!(this, __base),
                                                            __base
                                                        ),
                                                    ))
                                                })
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                                __tmp2.push(0);
                                                __tmp2
                                            };
                                            __tmp2.pop();
                                            (Ptr::<i8>::from_string_literal(b" ["))
                                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __s.append_chars(
                                            (*({
                                                std_filesystem_path::native(LvalueRef::bind(
                                                    (p1).clone(),
                                                ))
                                            })
                                            .const_cast()
                                            .upgrade()
                                            .deref())
                                            .chars(),
                                        );
                                        __s
                                    };
                                    __tmp2.pop();
                                    (Ptr::<i8>::from_string_literal(b"] ["))
                                        .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*({
                                        std_filesystem_path::native(LvalueRef::bind((p2).clone()))
                                    })
                                    .const_cast()
                                    .upgrade()
                                    .deref())
                                    .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            (Ptr::<i8>::from_string_literal(b"]"))
                                .with_c_str(|__s| __tmp2.extend_from_slice(__s));
                            __tmp2.push(0);
                            __tmp2
                        }))
                    );
                    make_shared_31(
                        __tmp_148.as_pointer(),
                        LvalueRef::bind((p1).clone()),
                        LvalueRef::bind((p2).clone()),
                        RvalueRef::bind(__tmp_149.as_pointer()),
                    )
                })),
            )
        };
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_filesystem_filesystem_error>>) {
        let _a0 = _a0.const_cast();
        std_system_error::constructor_8(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(field!(field!(this, __base), __base), __base), __vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_9(
            field_ptr!(this, state_),
            LvalueRef::bind(field_ptr!(_a0, state_)),
        );
    }
    pub fn path1(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            },
            path1
        ));
    }
    pub fn path2(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            },
            path2
        ));
    }
    pub fn what(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ref!(
            {
                std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                    LvalueRef::bind(field_ptr!(this, state_)),
                )
            },
            what
        )
        .decay();
    }
}
impl std_filesystem_path {
    fn __cpp2rust_decode(
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        s: LvalueRef<Const<Vec<i8>>>,
    ) {
        let s = s.const_cast();
        let result: Ptr<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        > = __return.clone();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return.clone(),
        );
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        let mut i: usize = 0_usize;
        'loop_: while { i } < { (*s.upgrade().deref()).len() - 1 } {
            let mut first: u32 = ((index!(s, i).read()) as u8) as u32;
            let mut length: usize = if first < 128_u32 {
                1
            } else {
                if first < 194_u32 {
                    0
                } else {
                    if first < 224_u32 {
                        2
                    } else {
                        if first < 240_u32 {
                            3
                        } else {
                            if first < 245_u32 { 4 } else { 0 }
                        }
                    }
                }
            } as usize;
            let mut c: u32 = if length == 1_usize {
                first
            } else {
                first & (255_u32 >> ((length).wrapping_add(1_usize)))
            };
            let mut valid: bool = (length != 0_usize)
                && ({ (i).wrapping_add(length) } <= { (*s.upgrade().deref()).len() - 1 });
            {
                let mut j: usize = 1_usize;
                'loop_: while (valid) && (j < length) {
                    'for_body: {
                        let mut next: u32 = ((index!(s, (i).wrapping_add(j)).read()) as u8) as u32;
                        valid = (next & 192_u32) == 128_u32;
                        c = (c << 6) | (next & 63_u32);
                    }
                    j.prefix_inc();
                }
            }
            if (!(valid))
                || ((length == 3_usize)
                    && ((c < 2048_u32) || ((c >= 55296_u32) && (c < 57344_u32))))
                || ((length == 4_usize) && ((c < 65536_u32) || (c > 1114111_u32)))
            {
                {
                    temporary!(__tmp_150: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ::libcc2rs::throw(
                        {
                            let __p = Ptr::alloc(
                                <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(
                                ),
                            );
                            std_filesystem_filesystem_error::constructor_1(
                                __p.clone(),
                                LvalueRef::bind(temporary!(
                                    __tmp_150 = Rc::new(RefCell::new({
                                        let mut __bytes = (Ptr::<i8>::from_string_literal(
                                            b"Cannot convert character sequence",
                                        ))
                                        .to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                )),
                                { make_error_code_25(std_errc_illegal_byte_sequence) },
                            );
                            __p
                        },
                        "filesystem_error",
                        [
                            ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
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
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind((result ).clone()) ,   c as i32   , )
            });
            i = { (i).wrapping_add(length) };
        }
        _returned_result.release();
        return;
    }
}
pub type std_filesystem_file_type = i8;
pub const std_filesystem_file_type_none: std_filesystem_file_type = 0;
pub const std_filesystem_file_type_not_found: std_filesystem_file_type = -1;
pub const std_filesystem_file_type_regular: std_filesystem_file_type = 1;
pub const std_filesystem_file_type_directory: std_filesystem_file_type = 2;
pub const std_filesystem_file_type_symlink: std_filesystem_file_type = 3;
pub const std_filesystem_file_type_block: std_filesystem_file_type = 4;
pub const std_filesystem_file_type_character: std_filesystem_file_type = 5;
pub const std_filesystem_file_type_fifo: std_filesystem_file_type = 6;
pub const std_filesystem_file_type_socket: std_filesystem_file_type = 7;
pub const std_filesystem_file_type_unknown: std_filesystem_file_type = 8;
pub type std_filesystem_perms = u32;
pub const std_filesystem_perms_none: std_filesystem_perms = 0;
pub const std_filesystem_perms_owner_read: std_filesystem_perms = 256;
pub const std_filesystem_perms_owner_write: std_filesystem_perms = 128;
pub const std_filesystem_perms_owner_exec: std_filesystem_perms = 64;
pub const std_filesystem_perms_owner_all: std_filesystem_perms = 448;
pub const std_filesystem_perms_group_read: std_filesystem_perms = 32;
pub const std_filesystem_perms_group_write: std_filesystem_perms = 16;
pub const std_filesystem_perms_group_exec: std_filesystem_perms = 8;
pub const std_filesystem_perms_group_all: std_filesystem_perms = 56;
pub const std_filesystem_perms_others_read: std_filesystem_perms = 4;
pub const std_filesystem_perms_others_write: std_filesystem_perms = 2;
pub const std_filesystem_perms_others_exec: std_filesystem_perms = 1;
pub const std_filesystem_perms_others_all: std_filesystem_perms = 7;
pub const std_filesystem_perms_all: std_filesystem_perms = 511;
pub const std_filesystem_perms_set_uid: std_filesystem_perms = 2048;
pub const std_filesystem_perms_set_gid: std_filesystem_perms = 1024;
pub const std_filesystem_perms_sticky_bit: std_filesystem_perms = 512;
pub const std_filesystem_perms_mask: std_filesystem_perms = 4095;
pub const std_filesystem_perms_unknown: std_filesystem_perms = 65535;
pub fn operator_bitand_151(
    mut a: std_filesystem_perms,
    mut b: std_filesystem_perms,
) -> std_filesystem_perms {
    return ((a as u32) & (b as u32)) as std_filesystem_perms;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_filesystem_file_status {
    #[offset(0)]
    #[byte_size(1)]
    type__: std_filesystem_file_type,
    #[offset(4)]
    #[byte_size(4)]
    perms_: std_filesystem_perms,
}
impl std_filesystem_file_status {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut type_: std_filesystem_file_type,
        mut p: std_filesystem_perms,
    ) {
        field!(this, type__).write(type_);
        field!(this, perms_).write(p);
    }
    pub fn type_3(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.const_cast();
        return field!(this, type__).read();
    }
    pub fn permissions_4(this: LvalueRef<Const<Self>>) -> std_filesystem_perms {
        let this = this.const_cast();
        return field!(this, perms_).read();
    }
    pub fn type_5(this: LvalueRef<Self>, mut type_: std_filesystem_file_type) {
        let this = this.as_pointer();
        field!(this, type__).write(type_);
    }
    pub fn permissions_6(this: LvalueRef<Self>, mut p: std_filesystem_perms) {
        let this = this.as_pointer();
        field!(this, perms_).write(p);
    }
}
impl Default for std_filesystem_file_status {
    fn default() -> Self {
        {
            std_filesystem_file_status {
                type__: std_filesystem_file_type_none,
                perms_: std_filesystem_perms_unknown,
            }
        }
    }
}
pub fn status_known_152(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        != std_filesystem_file_type_none;
}
pub fn exists_153(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ status_known_152({ *s.borrow() }) })
        && (({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
            != std_filesystem_file_type_not_found);
}
pub fn is_directory_154(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        == std_filesystem_file_type_directory;
}
pub fn is_regular_file_155(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        == std_filesystem_file_type_regular;
}
pub fn is_symlink_156(s: std_filesystem_file_status) -> bool {
    let s: Value<std_filesystem_file_status> = Rc::new(RefCell::new(s));
    return ({ std_filesystem_file_status::type_3(LvalueRef::bind(s.as_pointer())) })
        == std_filesystem_file_type_symlink;
}
pub fn is_other_157(mut s: std_filesystem_file_status) -> bool {
    return ({ exists_153(s) })
        && (!({ is_regular_file_155(s) }))
        && (!({ is_directory_154(s) }))
        && (!({ is_symlink_156(s) }));
}
pub fn __cpp2rust_set_errno_158(ec: LvalueRef<std_error_code>) {
    let ec = ec.as_pointer();
    {
        std_error_code::assign(
            LvalueRef::bind((ec).clone()),
            libcc2rs::cpp2rust_errno().read(),
            LvalueRef::bind(({ generic_category_23() }).const_cast()),
        )
    };
}
pub fn __cpp2rust_set_159(ec: LvalueRef<std_error_code>, mut e: std_errc) {
    let ec = ec.as_pointer();
    {
        std_error_code::assign(
            LvalueRef::bind((ec).clone()),
            e as i32,
            LvalueRef::bind(({ generic_category_23() }).const_cast()),
        )
    };
}
pub fn __cpp2rust_is_not_found_160(ec: LvalueRef<Const<std_error_code>>) -> bool {
    let ec = ec.const_cast();
    return (({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::ENOENT)
        || (({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::ENOTDIR);
}
pub fn __cpp2rust_type_161(st: LvalueRef<Const<libcc2rs::Stat>>) -> std_filesystem_file_type {
    let st = st.const_cast();
    let mut mode: u32 = field!(st, st_mode).read();
    return if ((mode) & 61440_u32) == ((32768) as u32) {
        std_filesystem_file_type_regular
    } else {
        if ((mode) & 61440_u32) == ((16384) as u32) {
            std_filesystem_file_type_directory
        } else {
            if ((mode) & 61440_u32) == ((8192) as u32) {
                std_filesystem_file_type_character
            } else {
                if ((mode) & 61440_u32) == ((24576) as u32) {
                    std_filesystem_file_type_block
                } else {
                    if ((mode) & 61440_u32) == ((4096) as u32) {
                        std_filesystem_file_type_fifo
                    } else {
                        if ((mode) & 61440_u32) == ((40960) as u32) {
                            std_filesystem_file_type_symlink
                        } else {
                            if ((mode) & 61440_u32) == ((49152) as u32) {
                                std_filesystem_file_type_socket
                            } else {
                                std_filesystem_file_type_unknown
                            }
                        }
                    }
                }
            }
        }
    };
}
pub fn __cpp2rust_status_162(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut follow: bool,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if (if follow {
        {
            let mut __tmp_151 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
            let mut __tmp_152 = { st.as_pointer() };
            match (__tmp_151).with_c_bytes(nix::sys::stat::stat) {
                Ok(__s) => {
                    (__tmp_152).with_mut(|__st| *__st = Stat::from_libc(&__s));
                    0
                }
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    -1
                }
            }
        }
    } else {
        libcc2rs::c_lstat(
            { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) },
            st.as_pointer(),
        )
    }) != 0
    {
        {
            __cpp2rust_set_errno_158(LvalueRef::bind((ec).clone()))
        };
        return {
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                if { __cpp2rust_is_not_found_160(LvalueRef::bind((ec).clone())) } {
                    std_filesystem_file_type_not_found
                } else {
                    if ({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::EOVERFLOW
                    {
                        std_filesystem_file_type_unknown
                    } else {
                        std_filesystem_file_type_none
                    }
                },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    return {
        let __v: Value<std_filesystem_file_status> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_filesystem_file_status::constructor_2(
            __v.as_pointer(),
            { __cpp2rust_type_161(LvalueRef::bind(st.as_pointer())) },
            {
                operator_bitand_151(
                    ({ (*st.borrow()).st_mode }) as std_filesystem_perms,
                    std_filesystem_perms_mask,
                )
            },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn status_163(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    return {
        __cpp2rust_status_162(
            LvalueRef::bind((p).clone()),
            true,
            LvalueRef::bind((ec).clone()),
        )
    };
}
pub fn status_164(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Value<std_filesystem_file_status> = Rc::new(RefCell::new({
        status_163(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    }));
    if ({ std_filesystem_file_status::type_3(LvalueRef::bind(result.as_pointer())) })
        == std_filesystem_file_type_none
    {
        {
            temporary!(__tmp_153: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_153 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"status")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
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
            )
        };
    }
    return *result.borrow();
}
pub fn symlink_status_165(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    return {
        __cpp2rust_status_162(
            LvalueRef::bind((p).clone()),
            false,
            LvalueRef::bind((ec).clone()),
        )
    };
}
pub fn symlink_status_166(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_file_status {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let result: Value<std_filesystem_file_status> = Rc::new(RefCell::new({
        symlink_status_165(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    }));
    if ({ std_filesystem_file_status::type_3(LvalueRef::bind(result.as_pointer())) })
        == std_filesystem_file_type_none
    {
        {
            temporary!(__tmp_154: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_154 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"symlink_status"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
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
            )
        };
    }
    return *result.borrow();
}
pub fn file_size_167(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_155 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
        let mut __tmp_156 = { st.as_pointer() };
        match (__tmp_155).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_156).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_158(LvalueRef::bind((ec).clone()))
        };
        return -1_i32 as u64;
    }
    let mut type_: std_filesystem_file_type =
        { __cpp2rust_type_161(LvalueRef::bind(st.as_pointer())) };
    if type_ != std_filesystem_file_type_regular {
        {
            __cpp2rust_set_159(
                LvalueRef::bind((ec).clone()),
                if type_ == std_filesystem_file_type_directory {
                    std_errc_is_a_directory
                } else {
                    std_errc_not_supported
                },
            )
        };
        return -1_i32 as u64;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    return { (*st.borrow()).st_size } as u64;
}
pub fn file_size_168(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: u64 = {
        file_size_167(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_157: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_157 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get file size"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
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
            )
        };
    }
    return result;
}
pub fn hard_link_count_169(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_158 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
        let mut __tmp_159 = { st.as_pointer() };
        match (__tmp_158).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_159).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_158(LvalueRef::bind((ec).clone()))
        };
        return -1_i32 as u64;
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    return { (*st.borrow()).st_nlink } as u64;
}
pub fn hard_link_count_170(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result: u64 = {
        hard_link_count_169(
            LvalueRef::bind((p).clone()),
            LvalueRef::bind(ec.as_pointer()),
        )
    };
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_160: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_160 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get link count"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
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
            )
        };
    }
    return result;
}pub fn last_write_time_171 ( p: LvalueRef<Const<std_filesystem_path >>, ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let p = p.const_cast();
    let ec = ec.as_pointer();
    let st: Value<libcc2rs::Stat> = Rc::new(RefCell::new(Default::default()));
    if {
        let mut __tmp_161 = { { std_filesystem_path::c_str(LvalueRef::bind((p).clone())) } };
        let mut __tmp_162 = { st.as_pointer() };
        match (__tmp_161).with_c_bytes(nix::sys::stat::stat) {
            Ok(__s) => {
                (__tmp_162).with_mut(|__st| *__st = Stat::from_libc(&__s));
                0
            }
            Err(__e) => {
                libcc2rs::cpp2rust_errno().write(__e as i32);
                -1
            }
        }
    } != 0
    {
        {
            __cpp2rust_set_errno_158(LvalueRef::bind((ec).clone()))
        };
        return {
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::min ( )
        };
    }
    ({ std_error_code::clear(LvalueRef::bind((ec).clone())) });
    let since_epoch: Value<std_chrono_duration_long__std_ratio_1__1000000000__> = Rc::new(
        RefCell::new({
            temporary!(__tmp_163: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_164: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_163,
                    std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                        __tmp_163.as_pointer(),
                        LvalueRef::bind(
                            (field_ptr!(field_ptr!(st.as_pointer(), st_mtim), tv_sec))
                                .reinterpret_cast::<i64>()
                        )
                    )
                );
                temporary!(
                    __tmp_164,
                    std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                        __tmp_164.as_pointer(),
                        LvalueRef::bind(field_ptr!(field_ptr!(st.as_pointer(), st_mtim), tv_nsec))
                    )
                );
                operator_add_45(
                    LvalueRef::bind(__tmp_163.as_pointer()),
                    LvalueRef::bind(__tmp_164.as_pointer()),
                )
            }
        }),
    );
    return {
        temporary!(__tmp_167: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_166: Value<std_chrono_duration_long__std_ratio_1__1__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_165: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_165 = Rc::new(RefCell::new(  { temporary!(__tmp_166, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(__tmp_166.as_pointer(), LvalueRef::bind(temporary!(__tmp_167 = Rc::new(RefCell::new(6437664000_i64 ))) )) ); operator_sub_46 ( LvalueRef ::bind ( since_epoch .as_pointer() ) , LvalueRef ::bind ( __tmp_166.as_pointer() ) , ) }   ))) )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    };
}pub fn last_write_time_172 ( p: LvalueRef<Const<std_filesystem_path >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let p = p.const_cast();
    let ec: Value<std_error_code> = Rc::new(RefCell::new(<std_error_code>::default()));
    let mut result : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ =   { last_write_time_171 ( LvalueRef ::bind ( (p ).clone() ) , LvalueRef ::bind ( ec .as_pointer() ) , ) }   ;
    if { std_error_code::to_bool(LvalueRef::bind(ec.as_pointer())) } {
        {
            temporary!(__tmp_168: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ::libcc2rs::throw(
                {
                    let __p = Ptr::alloc(
                        <std_filesystem_filesystem_error as ZeroInitialization>::zero_init(),
                    );
                    std_filesystem_filesystem_error::constructor_2(
                        __p.clone(),
                        LvalueRef::bind(temporary!(
                            __tmp_168 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"cannot get file time"))
                                        .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )),
                        LvalueRef::bind((p).clone()),
                        { (*ec.borrow()).clone() },
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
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
            )
        };
    }
    return result;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_filesystem_directory_entry {
    #[offset(0)]
    #[byte_size(32)]
    path_: std_filesystem_path,
    #[offset(32)]
    #[byte_size(1)]
    type__: std_filesystem_file_type,
}
impl std_filesystem_directory_entry {
    pub fn constructor_1(this: Ptr<Self>) {
        std_filesystem_path::constructor_1(field_ptr!(this, path_));
        field!(this, type__).write(std_filesystem_file_type_none);
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_filesystem_directory_entry>) {
        let other = other.as_pointer();
        std_filesystem_path::constructor_3(
            field_ptr!(this, path_),
            RvalueRef::bind(field_ptr!(other, path_)),
        );
        field!(this, type__).write({ (*other.upgrade().deref()).type__ });
    }
    pub fn constructor_4(this: Ptr<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let p = p.const_cast();
        field!(this, path_).write((*p.upgrade().deref()).clone());
        field!(this, type__).write(std_filesystem_file_type_none);
        {
            std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this.clone()))
        };
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.const_cast();
        let ec = ec.as_pointer();
        field!(this, path_).write((*p.upgrade().deref()).clone());
        field!(this, type__).write(std_filesystem_file_type_none);
        {
            std_filesystem_directory_entry::refresh_14(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
        if { std_error_code::to_bool(LvalueRef::bind((ec).clone())) } {
            {
                std_filesystem_path::clear(LvalueRef::bind(field_ptr!(this, path_)))
            };
        }
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut type_: std_filesystem_file_type,
    ) {
        let p = p.const_cast();
        field!(this, path_).write((*p.upgrade().deref()).clone());
        field!(this, type__).write(type_);
    }
    pub fn assign_9(this: LvalueRef<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let this = this.as_pointer();
        let p = p.const_cast();
        assign!(*field_ptr!(this, path_) = p);
        {
            std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this.clone()))
        };
    }
    pub fn assign_10(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_pointer();
        let p = p.const_cast();
        let ec = ec.as_pointer();
        assign!(*field_ptr!(this, path_) = p);
        {
            std_filesystem_directory_entry::refresh_14(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn replace_filename_11(this: LvalueRef<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let this = this.as_pointer();
        let p = p.const_cast();
        {
            std_filesystem_path::replace_filename(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((p).clone()),
            )
        };
        {
            std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this.clone()))
        };
    }
    pub fn replace_filename_12(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_pointer();
        let p = p.const_cast();
        let ec = ec.as_pointer();
        {
            std_filesystem_path::replace_filename(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((p).clone()),
            )
        };
        {
            std_filesystem_directory_entry::refresh_14(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn refresh_13(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_169: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                    __tmp_169 = Rc::new(RefCell::new({
                        symlink_status_166(LvalueRef::bind(field_ptr!(this, path_)))
                    }))
                )))
            };
            field!(this, type__).write(__rhs)
        };
    }
    pub fn refresh_14(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) {
        let this = this.as_pointer();
        let ec = ec.as_pointer();
        {
            temporary!(__tmp_170: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = {
                std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                    __tmp_170 = Rc::new(RefCell::new({
                        symlink_status_165(
                            LvalueRef::bind(field_ptr!(this, path_)),
                            LvalueRef::bind((ec).clone()),
                        )
                    }))
                )))
            };
            field!(this, type__).write(__rhs)
        };
    }
    pub fn path(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, path_));
    }
    pub fn to_pconststd_filesystem_path(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, path_));
    }
    pub fn exists_17(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            exists_153({
                std_filesystem_directory_entry::known_status_54(LvalueRef::bind(this.clone()))
            })
        };
    }
    pub fn exists_18(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            exists_153({
                std_filesystem_directory_entry::known_status_55(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ec).clone()),
                )
            })
        };
    }
    pub fn is_block_file_19(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_block;
    }
    pub fn is_block_file_20(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_block;
    }
    pub fn is_character_file_21(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_character;
    }
    pub fn is_character_file_22(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_character;
    }
    pub fn is_directory_23(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_directory;
    }
    pub fn is_directory_24(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_directory;
    }
    pub fn is_fifo_25(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_fifo;
    }
    pub fn is_fifo_26(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_fifo;
    }
    pub fn is_other_27(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            is_other_157({
                std_filesystem_directory_entry::known_status_54(LvalueRef::bind(this.clone()))
            })
        };
    }
    pub fn is_other_28(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            is_other_157({
                std_filesystem_directory_entry::known_status_55(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ec).clone()),
                )
            })
        };
    }
    pub fn is_regular_file_29(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_regular;
    }
    pub fn is_regular_file_30(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_regular;
    }
    pub fn is_socket_31(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({ std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) })
            == std_filesystem_file_type_socket;
    }
    pub fn is_socket_32(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return ({
            std_filesystem_directory_entry::type_53(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((ec).clone()),
            )
        }) == std_filesystem_file_type_socket;
    }
    pub fn is_symlink_33(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return {
            temporary!(__tmp_171: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (if field!(this, type__).read() != std_filesystem_file_type_none {
                field!(this, type__).read()
            } else {
                {
                    std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                        __tmp_171 = Rc::new(RefCell::new({
                            std_filesystem_directory_entry::symlink_status_43(LvalueRef::bind(
                                this.clone(),
                            ))
                        }))
                    )))
                }
            }) == std_filesystem_file_type_symlink
        };
    }
    pub fn is_symlink_34(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
        return {
            temporary!(__tmp_172: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (if field!(this, type__).read() != std_filesystem_file_type_none {
                field!(this, type__).read()
            } else {
                {
                    std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                        __tmp_172 = Rc::new(RefCell::new({
                            std_filesystem_directory_entry::symlink_status_44(
                                LvalueRef::bind(this.clone()),
                                LvalueRef::bind((ec).clone()),
                            )
                        }))
                    )))
                }
            }) == std_filesystem_file_type_symlink
        };
    }
    pub fn file_size_35(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        return { file_size_168(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn file_size_36(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> u64 {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            file_size_167(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn hard_link_count_37(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        return { hard_link_count_170(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn hard_link_count_38(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> u64 {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            hard_link_count_169(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }    pub fn last_write_time_39 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.const_cast();
        return { last_write_time_172(LvalueRef::bind(field_ptr!(this, path_))) };
    }    pub fn last_write_time_40 ( this: LvalueRef<Const<Self>> , ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            last_write_time_171(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn status_41(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.const_cast();
        return { status_164(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn status_42(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            status_163(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn symlink_status_43(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.const_cast();
        return { symlink_status_166(LvalueRef::bind(field_ptr!(this, path_))) };
    }
    pub fn symlink_status_44(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            symlink_status_165(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind((ec).clone()),
            )
        };
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_eq_140(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_ne_141(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_lt_142(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_le_143(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_gt_144(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    pub fn operator_ge(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            operator_ge_145(
                LvalueRef::bind(field_ptr!(this, path_)),
                LvalueRef::bind(field_ptr!(other, path_)),
            )
        };
    }
    fn has_type(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(this, type__).read() != std_filesystem_file_type_none)
            && (field!(this, type__).read() != std_filesystem_file_type_symlink);
    }
    fn type_52(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.const_cast();
        return {
            temporary!(__tmp_173: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if { std_filesystem_directory_entry::has_type(LvalueRef::bind(this.clone())) } {
                field!(this, type__).read()
            } else {
                {
                    std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                        __tmp_173 = Rc::new(RefCell::new({
                            std_filesystem_directory_entry::status_41(LvalueRef::bind(this.clone()))
                        }))
                    )))
                }
            }
        };
    }
    fn type_53(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_type {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        if { std_filesystem_directory_entry::has_type(LvalueRef::bind(this.clone())) } {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
            return field!(this, type__).read();
        }
        return {
            temporary!(__tmp_174: Value<std_filesystem_file_status > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_filesystem_file_status::type_3(LvalueRef::bind(temporary!(
                    __tmp_174 = Rc::new(RefCell::new({
                        std_filesystem_directory_entry::status_42(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind((ec).clone()),
                        )
                    }))
                )))
            }
        };
    }
    fn known_status_54(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.const_cast();
        return {
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                { std_filesystem_directory_entry::type_52(LvalueRef::bind(this.clone())) },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn known_status_55(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.const_cast();
        let ec = ec.as_pointer();
        return {
            let __v: Value<std_filesystem_file_status> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_filesystem_file_status::constructor_2(
                __v.as_pointer(),
                {
                    std_filesystem_directory_entry::type_53(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((ec).clone()),
                    )
                },
                std_filesystem_perms_unknown,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(80)]
pub struct std_filesystem___cpp2rust_directory {
    #[offset(0)]
    #[byte_size(40)]
    pub entry: std_filesystem_directory_entry,
    #[offset(40)]
    #[byte_size(32)]
    path_: std_filesystem_path,
    #[offset(72)]
    #[byte_size(8)]
    directory_: Ptr<libcc2rs::CDir>,
}
impl std_filesystem___cpp2rust_directory {
    pub fn constructor_1(
        this: Ptr<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut skip_permission_denied: bool,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.const_cast();
        let ec = ec.as_pointer();
        std_filesystem_directory_entry::constructor_1(field_ptr!(this, entry));
        field!(this, path_).write((*p.upgrade().deref()).clone());
        field!(this, directory_).write(
            match ({ std_filesystem_path::c_str(LvalueRef::bind((p).clone())) }).with_c_bytes(
                |__path| {
                    nix::dir::Dir::open(
                        __path,
                        nix::fcntl::OFlag::O_RDONLY,
                        nix::sys::stat::Mode::empty(),
                    )
                },
            ) {
                Ok(__dir) => Ptr::alloc(CDir::from_dir(__dir)),
                Err(__e) => {
                    libcc2rs::cpp2rust_errno().write(__e as i32);
                    Ptr::null()
                }
            },
        );
        if !((field!(this, directory_).cloned()).is_null()) {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
            return;
        }
        ({ __cpp2rust_set_errno_158(LvalueRef::bind((ec).clone())) });
        if (skip_permission_denied)
            && (({ std_error_code::value(LvalueRef::bind((ec).clone())) }) == libc::EACCES)
        {
            {
                std_error_code::clear(LvalueRef::bind((ec).clone()))
            };
        }
    }
    pub fn is_open(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((field!(this, directory_).cloned()).is_null());
    }
    pub fn advance(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_pointer();
        let ec = ec.as_pointer();
        {
            std_error_code::clear(LvalueRef::bind((ec).clone()))
        };
        'loop_: while true {
            libcc2rs::cpp2rust_errno().write(0);
            let mut next: Ptr<libcc2rs::Dirent> = (field!(this, directory_).cloned()).with(|__d| {
                let __i = __d.pos.get();
                if __i >= __d.entries.len() {
                    Ptr::null()
                } else {
                    __d.pos.set(__i + 1);
                    let __e = &__d.entries[__i];
                    Ptr::alloc(Dirent::from_entry(__e.0, &__e.1, __e.2))
                }
            });
            if (next).is_null() {
                if (libcc2rs::cpp2rust_errno().read()) != 0 {
                    {
                        __cpp2rust_set_errno_158(LvalueRef::bind((ec).clone()))
                    };
                }
                return false;
            }
            let name: Value<Vec<i8>> = Rc::new(RefCell::new({
                let mut __bytes = (array_field_ptr!(next, d_name)).to_c_bytes();
                __bytes.push(0);
                __bytes
            }));
            let _dtor_name = DestroyGuard::new(&name);
            if ((Ptr::<i8>::from_string_literal(b".")).with_c_str(|__s| {
                (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] != *__s
            })) && ((Ptr::<i8>::from_string_literal(b"..")).with_c_str(|__s| {
                (*name.borrow())[..(*name.borrow()).len().saturating_sub(1)] != *__s
            })) {
                {
                    temporary!(__tmp_177: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_176: Value<std_filesystem_path > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_175: Value<std_filesystem_directory_entry > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_175,
                            std_filesystem_directory_entry::constructor_6(
                                __tmp_175.as_pointer(),
                                LvalueRef::bind(temporary!(__tmp_176, {
                                    temporary!(
                                        __tmp_177,
                                        std_filesystem_path::constructor_5(
                                            __tmp_177.as_pointer(),
                                            LvalueRef::bind(name.as_pointer()),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    operator_div_139(
                                        __tmp_176.as_pointer(),
                                        LvalueRef::bind(field_ptr!(this, path_)),
                                        LvalueRef::bind(__tmp_177.as_pointer()),
                                    )
                                })),
                                {
                                    std_filesystem___cpp2rust_directory::type_(
                                        field!(next, d_type).read(),
                                    )
                                }
                            )
                        );
                        assign!(*field_ptr!(this, entry) = RvalueRef(__tmp_175))
                    }
                };
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn type_(mut t: u8) -> std_filesystem_file_type {
        'switch: {
            match { t as i32 } {
                __v if __v == ((8_u32) as i32) => {
                    return std_filesystem_file_type_regular;
                }
                __v if __v == ((4_u32) as i32) => {
                    return std_filesystem_file_type_directory;
                }
                __v if __v == ((10_u32) as i32) => {
                    return std_filesystem_file_type_symlink;
                }
                __v if __v == ((6_u32) as i32) => {
                    return std_filesystem_file_type_block;
                }
                __v if __v == ((2_u32) as i32) => {
                    return std_filesystem_file_type_character;
                }
                __v if __v == ((1_u32) as i32) => {
                    return std_filesystem_file_type_fifo;
                }
                __v if __v == ((12_u32) as i32) => {
                    return std_filesystem_file_type_socket;
                }
                _ => {
                    return std_filesystem_file_type_none;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
}
impl Destructible for std_filesystem___cpp2rust_directory {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, directory_).cloned()).is_null()) {
            {
                (field!(this, directory_).cloned()).delete();
                0
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, path_)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, entry)));
    }
}
pub fn operator_shl_173(
    o: LvalueRef<Stream>,
    p: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) -> LvalueRef<Stream> {
    let o = o.as_pointer();
    let p = p.const_cast();
    return LvalueRef::bind({
        {
            {
                {
                    {
                        o.with_mut(|__v: &mut Stream| __v.put('(' as i8));
                    };
                    {
                        let mut __tmp_178 = { *(*p.upgrade().deref()).0.borrow() };
                        o.with_mut(|__v: &mut Stream| __v.put(__tmp_178));
                    }
                };
                {
                    o.with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b", ")))
                    });
                }
            };
            {
                let mut __tmp_179 = { (*(*p.upgrade().deref()).1.borrow()).clone() };
                o.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_179)));
            }
        };
        {
            o.with_mut(|__v: &mut Stream| __v.put(')' as i8));
            (o).clone()
        }
    });
}
pub fn operator_shl_174(
    o: LvalueRef<Stream>,
    p: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) -> LvalueRef<Stream> {
    let o = o.as_pointer();
    let p = p.const_cast();
    return LvalueRef::bind({
        {
            {
                {
                    {
                        o.with_mut(|__v: &mut Stream| __v.put('(' as i8));
                    };
                    {
                        let mut __tmp_180 = { *(*p.upgrade().deref()).0.borrow() };
                        o.with_mut(|__v: &mut Stream| __v.put(__tmp_180));
                    }
                };
                {
                    o.with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b", ")))
                    });
                }
            };
            {
                let mut __tmp_181 = { *(*p.upgrade().deref()).1.borrow() };
                o.with_mut(|__v: &mut Stream| __v.put(__tmp_181));
            }
        };
        {
            o.with_mut(|__v: &mut Stream| __v.put(')' as i8));
            (o).clone()
        }
    });
}
pub fn operator_shl_175(
    o: LvalueRef<Stream>,
    v: LvalueRef<Const<CxxVector<(Value<i32>, Value<Vec<i8>>)>>>,
) -> LvalueRef<Stream> {
    let o = o.as_pointer();
    let v = v.const_cast();
    {
        o.with_mut(|__v: &mut Stream| __v.put('[' as i8));
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < { (*v.upgrade().deref()).size() } {
            'for_body: {
                operator_shl_173(
                    LvalueRef::bind({
                        let mut __tmp_182 = {
                            if i != 0 {
                                Ptr::<i8>::from_string_literal(b", ")
                            } else {
                                Ptr::<i8>::from_string_literal(b"")
                            }
                        };
                        o.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_182)));
                        (o).clone()
                    }),
                    LvalueRef::bind({ (*v.upgrade().deref()).element(i) }),
                );
            }
            i.prefix_inc();
        }
    }
    return LvalueRef::bind({
        o.with_mut(|__v: &mut Stream| __v.put(']' as i8));
        (o).clone()
    });
}
pub fn operator_shl_176(
    o: LvalueRef<Stream>,
    v: LvalueRef<Const<CxxVector<i32>>>,
) -> LvalueRef<Stream> {
    let o = o.as_pointer();
    let v = v.const_cast();
    {
        o.with_mut(|__v: &mut Stream| __v.put('[' as i8));
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < { (*v.upgrade().deref()).size() } {
            'for_body: {
                match (
                    {
                        let mut __tmp_184 = {
                            if i != 0 {
                                Ptr::<i8>::from_string_literal(b", ")
                            } else {
                                Ptr::<i8>::from_string_literal(b"")
                            }
                        };
                        o.with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_184)));
                        (o).clone()
                    },
                    { ({ (*v.upgrade().deref()).element(i) }).read() },
                ) {
                    (__tmp_183, mut __tmp_185) => {
                        __tmp_183.with_mut(|__v: &mut Stream| __v.put(__tmp_185));
                    }
                };
            }
            i.prefix_inc();
        }
    }
    return LvalueRef::bind({
        o.with_mut(|__v: &mut Stream| __v.put(']' as i8));
        (o).clone()
    });
}
pub fn print_177(
    t: LvalueRef<Const<i32>>,
    a_1: Ptr<i8>,
    a_2: LvalueRef<Const<f64>>,
    a_3: LvalueRef<Const<i8>>,
) {
    let t = t.const_cast();
    let a_2 = a_2.const_cast();
    let a_3 = a_3.const_cast();
    {
        let mut __tmp_186 = { t.read() };
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_186));
    };
    {
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            };
            {
                let mut __tmp_187 = { (a_1).clone() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_187)));
            }
        };
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                };
                {
                    let mut __tmp_188 = { a_2.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_188));
                }
            };
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                };
                {
                    let mut __tmp_189 = { a_3.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_189));
                }
            }
        }
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
}
pub fn print_178(t: LvalueRef<Const<CxxVector<(Value<i32>, Value<Vec<i8>>)>>>) {
    let t = t.const_cast();
    operator_shl_175(
        LvalueRef::bind(libcc2rs::cout()),
        LvalueRef::bind((t).clone()),
    );
    ();
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
}
pub fn print_179(
    t: LvalueRef<Const<Vec<i8>>>,
    a_1: LvalueRef<Const<i32>>,
    a_2: LvalueRef<Const<i32>>,
    a_3: LvalueRef<Const<i32>>,
    a_4: LvalueRef<Const<i32>>,
) {
    let t = t.const_cast();
    let a_1 = a_1.const_cast();
    let a_2 = a_2.const_cast();
    let a_3 = a_3.const_cast();
    let a_4 = a_4.const_cast();
    {
        libcc2rs::cout()
            .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*t.upgrade().deref()))));
    };
    {
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            };
            {
                let mut __tmp_190 = { a_1.read() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_190));
            }
        };
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                };
                {
                    let mut __tmp_191 = { a_2.read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_191));
                }
            };
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    };
                    {
                        let mut __tmp_192 = { a_3.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_192));
                    }
                };
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    };
                    {
                        let mut __tmp_193 = { a_4.read() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_193));
                    }
                }
            }
        }
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
}
pub fn print_180(t: LvalueRef<Const<(Value<i32>, Value<i32>)>>) {
    let t = t.const_cast();
    operator_shl_174(
        LvalueRef::bind(libcc2rs::cout()),
        LvalueRef::bind((t).clone()),
    );
    ();
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
}
pub fn print_181(t: LvalueRef<Const<i32>>) {
    let t = t.const_cast();
    {
        let mut __tmp_194 = { t.read() };
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_194));
    };
    ();
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
}
pub fn print_182(t: LvalueRef<Const<CxxVector<i32>>>, a: LvalueRef<Const<bool>>) {
    let t = t.const_cast();
    let a = a.const_cast();
    operator_shl_176(
        LvalueRef::bind(libcc2rs::cout()),
        LvalueRef::bind((t).clone()),
    );
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
        };
        {
            let mut __tmp_195 = { a.read() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_195));
        }
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
}
pub fn str_183(__return: Ptr<Vec<i8>>, mut x: u128) {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    let mut __do_while = true;
    'loop_: while __do_while
        || ({
            x = { (x).wrapping_div(10_u128) };
            x
        } != 0)
    {
        __do_while = false;
        {
            (*s.borrow_mut()).append_chars(&[((('0' as i8) as i32)
                + (((x).wrapping_rem(10_u128)) as i32))
                as i8]);
        };
    }
    {
        temporary!(__tmp_196: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_197: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_196 = Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay()))));
            temporary!(
                __tmp_197 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (s.decay()).to_last()
                )))
            );
            reverse_184(
                ParameterObject::bind(__tmp_196.as_pointer()),
                ParameterObject::bind(__tmp_197.as_pointer()),
            )
        }
    };
    __return.write((*s.borrow_mut()).take_chars());
    return;
}
thread_local!(
    pub static P_185: Value<i32> = Rc::new(RefCell::new(998244353));
);
pub fn operator_add_186(a: mint, mut b: mint) -> mint {
    let a: Value<mint> = Rc::new(RefCell::new(a));
    return *({ mint::operator_add_assign(LvalueRef::bind(a.as_pointer()), b) })
        .as_pointer()
        .upgrade()
        .deref();
}
pub fn operator_mul_187(a: mint, mut b: mint) -> mint {
    let a: Value<mint> = Rc::new(RefCell::new(a));
    return *({ mint::operator_mul_assign(LvalueRef::bind(a.as_pointer()), b) })
        .as_pointer()
        .upgrade()
        .deref();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct mint {
    #[offset(0)]
    pub v: i32,
}
impl mint {
    pub fn constructor_1(this: Ptr<Self>, mut x: i64) {
        field!(this, v).write(
            (((x % (P_185.with(|rc| *rc.borrow()) as i64))
                + (P_185.with(|rc| *rc.borrow()) as i64))
                % (P_185.with(|rc| *rc.borrow()) as i64)) as i32,
        );
    }
    pub fn operator_add_assign(this: LvalueRef<Self>, mut o: mint) -> LvalueRef<mint> {
        let this = this.as_pointer();
        if ({
            {
                field!(this, v).with_mut(|__v| *__v = *__v + o.v)
            };
            field!(this, v).read()
        }) >= P_185.with(|rc| *rc.borrow())
        {
            {
                let __rhs = P_185.with(|rc| *rc.borrow());
                field!(this, v).with_mut(|__v| *__v = *__v - __rhs)
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_mul_assign(this: LvalueRef<Self>, mut o: mint) -> LvalueRef<mint> {
        let this = this.as_pointer();
        field!(this, v).write(
            (((1_i64 * (field!(this, v).read() as i64)) * (o.v as i64))
                % (P_185.with(|rc| *rc.borrow()) as i64)) as i32,
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn pow(this: LvalueRef<Const<Self>>, mut e: i64) -> mint {
        let this = this.const_cast();
        object!(r, mint::constructor_1(1_i64));
        let b: Value<mint> = Rc::new(RefCell::new(*this.upgrade().deref()));
        'loop_: while e != 0 {
            'for_body: {
                if (e & 1_i64) != 0 {
                    mint::operator_mul_assign(LvalueRef::bind(r.as_pointer()), { *b.borrow() });
                }
            }
            {
                e >>= 1;
                mint::operator_mul_assign(LvalueRef::bind(b.as_pointer()), { *b.borrow() })
            };
        }
        return *r.borrow();
    }
    pub fn inv(this: LvalueRef<Const<Self>>) -> mint {
        let this = this.const_cast();
        return {
            mint::pow(
                LvalueRef::bind(this.clone()),
                (P_185.with(|rc| *rc.borrow()) - 2) as i64,
            )
        };
    }
}
pub fn ntt_188(a: LvalueRef<CxxVector<mint>>, mut inv: bool) {
    let a = a.as_pointer();
    let mut n: i32 = ((*a.upgrade().deref()).size()) as i32;
    {
        let mut i: i32 = 1;
        let mut j: i32 = 0;
        'loop_: while i < n {
            'for_body: {
                let mut b: i32 = n >> 1;
                'loop_: while (j & b) != 0 {
                    'for_body: {
                        j ^= b;
                    }
                    b >>= 1;
                }
                j ^= b;
                if i < j {
                    swap(
                        ({ (*a.upgrade().deref()).element(i as usize) }).bind_lvalue(),
                        ({ (*a.upgrade().deref()).element(j as usize) }).bind_lvalue(),
                    );
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut len: i32 = 2;
        'loop_: while len <= n {
            'for_body: {
                let w: Value<mint> = Rc::new(RefCell::new({
                    temporary!(__tmp_198: Value<mint > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        mint::pow(
                            LvalueRef::bind(temporary!(
                                __tmp_198,
                                mint::constructor_1(__tmp_198.as_pointer(), 3_i64)
                            )),
                            ((P_185.with(|rc| *rc.borrow()) - 1) / len) as i64,
                        )
                    }
                }));
                if inv {
                    let __rhs = { mint::inv(LvalueRef::bind(w.as_pointer())) };
                    (*w.borrow_mut()) = __rhs;
                }
                {
                    let mut i: i32 = 0;
                    'loop_: while i < n {
                        'for_body: {
                            object!(x, mint::constructor_1(1_i64));
                            {
                                let mut k: i32 = 0;
                                'loop_: while k < (len / 2) {
                                    'for_body: {
                                        let mut u: mint =
                                            *({ (*a.upgrade().deref()).element((i + k) as usize) })
                                                .upgrade()
                                                .deref();
                                        let mut t: mint = {
                                            operator_mul_187(
                                                {
                                                    *({
                                                        (*a.upgrade().deref())
                                                            .element(((i + k) + (len / 2)) as usize)
                                                    })
                                                    .upgrade()
                                                    .deref()
                                                },
                                                { *x.borrow() },
                                            )
                                        };
                                        let __rhs = { operator_add_186(u, t) };
                                        ({ (*a.upgrade().deref()).element((i + k) as usize) })
                                            .write(__rhs);
                                        let __rhs = {
                                            operator_add_186(u, {
                                                let __v: Value<mint> = Rc::new(RefCell::new(
                                                    ZeroInitialization::zero_init(),
                                                ));
                                                mint::constructor_1(
                                                    __v.as_pointer(),
                                                    (P_185.with(|rc| *rc.borrow()) - t.v) as i64,
                                                );
                                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                            })
                                        };
                                        ({
                                            (*a.upgrade().deref())
                                                .element(((i + k) + (len / 2)) as usize)
                                        })
                                        .write(__rhs);
                                        mint::operator_mul_assign(
                                            LvalueRef::bind(x.as_pointer()),
                                            { *w.borrow() },
                                        );
                                    }
                                    k.prefix_inc();
                                }
                            }
                        }
                        i += len;
                    }
                }
            }
            len <<= 1;
        }
    }
    if inv {
        let mut d: mint = {
            temporary!(__tmp_199: Value<mint > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                mint::inv(LvalueRef::bind(temporary!(
                    __tmp_199,
                    mint::constructor_1(__tmp_199.as_pointer(), n as i64)
                )))
            }
        };
        {
            let __begin2: Value<RandomAccessIterator<mint>> =
                Rc::new(RefCell::new((*a.upgrade().deref()).begin()));
            let __end2: Value<RandomAccessIterator<mint>> =
                Rc::new(RefCell::new((*a.upgrade().deref()).end()));
            'loop_: for _ in Iterator::new(
                (__begin2.as_pointer()).bind_lvalue(),
                (__end2.as_pointer()).bind_lvalue_const(),
            ) {
                let x: Ptr<mint> =
                    (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                        .as_pointer();
                mint::operator_mul_assign(LvalueRef::bind((x).clone()), d);
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_200: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_201: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_202: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_200 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_201 = Rc::new(RefCell::new(3.5_f64)));
            temporary!(__tmp_202 = Rc::new(RefCell::new('c' as i8)));
            print_177(
                LvalueRef::bind(__tmp_200.as_pointer()),
                Ptr::<i8>::from_string_literal(b"two"),
                LvalueRef::bind(__tmp_201.as_pointer()),
                LvalueRef::bind(__tmp_202.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_204: Value<Box<[ (Value<i32>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_203: Value<CxxVector<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_203,
                CxxVector::construct(
                    __tmp_203.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_204 = Rc::new(RefCell::new(Box::<[_]>::from([
                                (
                                    Rc::new(RefCell::new(1)),
                                    Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                ),
                                (
                                    Rc::new(RefCell::new(2)),
                                    Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                ),
                            ])))
                        )
                        .decay(),
                        2
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            print_178(LvalueRef::bind(__tmp_203.as_pointer()))
        }
    };
    {
        temporary!(__tmp_205: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_206: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_207: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_208: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_209: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_205, {
                str_183(__tmp_205.as_pointer(), 1_u128 << 100)
            });
            temporary!(__tmp_206 = Rc::new(RefCell::new({ __lg_189(1000,) })));
            temporary!(__tmp_207 = Rc::new(RefCell::new({ __gcd_190(84, 36,) })));
            temporary!(__tmp_208 = Rc::new(RefCell::new((1_u64).leading_zeros() as i32)));
            temporary!(__tmp_209 = Rc::new(RefCell::new((8_u32).trailing_zeros() as i32)));
            print_179(
                LvalueRef::bind(__tmp_205.as_pointer()),
                LvalueRef::bind(__tmp_206.as_pointer()),
                LvalueRef::bind(__tmp_207.as_pointer()),
                LvalueRef::bind(__tmp_208.as_pointer()),
                LvalueRef::bind(__tmp_209.as_pointer()),
            )
        }
    };
    object!(a, CxxVector<mint>, |a| CxxVector::construct(
        a.clone(),
        (8_usize,)
    ));
    object!(b, CxxVector<mint>, |b| CxxVector::construct(
        b.clone(),
        (8_usize,)
    ));
    {
        let mut i: i32 = 0;
        'loop_: while i < 4 {
            'for_body: {
                {
                    let __rhs = {
                        let __v: Value<mint> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        mint::constructor_1(__v.as_pointer(), (i + 1) as i64);
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                    ({ (*a.borrow()).element(i as usize) }).write(__rhs);
                    let __rhs = {
                        let __v: Value<mint> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        mint::constructor_1(__v.as_pointer(), (2 * i) as i64);
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                    ({ (*b.borrow()).element(i as usize) }).write(__rhs)
                };
            }
            i.prefix_inc();
        }
    }
    ({ ntt_188(LvalueRef::bind(a.as_pointer()), false) });
    {
        ntt_188(LvalueRef::bind(b.as_pointer()), false)
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 8 {
            'for_body: {
                {
                    let _o: mint = *({ (*b.borrow()).element(i as usize) }).upgrade().deref();
                    mint::operator_mul_assign(
                        LvalueRef::bind({ (*a.borrow()).element(i as usize) }),
                        _o,
                    )
                };
            }
            i.prefix_inc();
        }
    }
    ({ ntt_188(LvalueRef::bind(a.as_pointer()), true) });
    {
        let __begin1: Value<RandomAccessIterator<mint>> =
            Rc::new(RefCell::new((*a.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<mint>> = Rc::new(RefCell::new((*a.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: mint =
                *(Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .upgrade()
                    .deref();
            {
                {
                    let mut __tmp_210 = { x.v };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_210));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.endl());
    };
    let cmp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(Generic, {}, |x: LvalueRef<
        Const<(Value<i32>, Value<i32>)>,
    >,
                                                                                y: LvalueRef<
        Const<(Value<i32>, Value<i32>)>,
    >|
     -> bool {
        let x = x.const_cast();
        let y = y.const_cast();
        return { *(*x.upgrade().deref()).1.borrow() } > { *(*y.upgrade().deref()).1.borrow() };
    })));
    object!(q, std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__::constructor_2(LvalueRef::bind(cmp .as_pointer() )));
    {
        temporary!(__tmp_211: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_212: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_211 = Rc::new(RefCell::new(1)));
            temporary!(__tmp_212 = Rc::new(RefCell::new(5)));
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__::emplace_19_int_int ( LvalueRef::bind(q .as_pointer() ) , RvalueRef ::bind ( __tmp_211.as_pointer() ) , RvalueRef ::bind ( __tmp_212.as_pointer() ) , )
        }
    };
    {
        temporary!(__tmp_213: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_214: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_213 = Rc::new(RefCell::new(2)));
            temporary!(__tmp_214 = Rc::new(RefCell::new(3)));
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__::emplace_19_int_int ( LvalueRef::bind(q .as_pointer() ) , RvalueRef ::bind ( __tmp_213.as_pointer() ) , RvalueRef ::bind ( __tmp_214.as_pointer() ) , )
        }
    };
    {
        print_180 ( LvalueRef ::bind ( (  { std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__::top ( LvalueRef::bind(q .as_pointer() ) , ) }   ).const_cast() ) , )
    };
    let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[Box<[i32]>]>::from([
        Box::<[i32]>::from([1, 2, 3]),
        Box::<[i32]>::from([4, 5, 6]),
    ])));
    let s: Value<i32> = Rc::new(RefCell::new(0));
    {
        let __begin1: Value<Ptr<Box<[i32]>>> = Rc::new(RefCell::new({
            array_begin_191(LvalueRef::bind(m.as_pointer()))
        }));
        let __end1: Value<Ptr<Box<[i32]>>> = Rc::new(RefCell::new({
            array_end_192(LvalueRef::bind(m.as_pointer()))
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let __decomp_193: Ptr<Box<[i32]>> = (*__begin1.borrow()).clone();
            let x: Ptr<i32> = __decomp_193.decay();
            let y: Ptr<i32> = __decomp_193.decay().offset((1) as isize);
            let z: Ptr<i32> = __decomp_193.decay().offset((2) as isize);
            (*s.borrow_mut()) += ((x.read()) * (y.read())) * (z.read());
        }
    }
    ({ print_181(LvalueRef::bind(s.as_pointer())) });
    let start : Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(  { std_chrono_steady_clock::now ( ) }   )) ;
    object!(rng,  std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  , |rng| { temporary!(__tmp_216: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_215: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::constructor_2(rng.clone(),   ( { std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(temporary!(__tmp_215 = Rc::new(RefCell::new(  { std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(temporary!(__tmp_216 = Rc::new(RefCell::new(  { std_chrono_steady_clock::now ( ) }   )))) , ) }   )))) , ) } ) as u64   )  });
    object!(p, CxxVector<i32>, |p| CxxVector::construct(
        p.clone(),
        (10_usize,)
    ));
    {
        temporary!(__tmp_217: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_218: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_217 = Rc::new(RefCell::new((*p.borrow()).begin())));
            temporary!(__tmp_218 = Rc::new(RefCell::new((*p.borrow()).end())));
            iota_194(
                ParameterObject::bind(__tmp_217.as_pointer()),
                ParameterObject::bind(__tmp_218.as_pointer()),
                0,
            )
        }
    };
    {
        temporary!(__tmp_219: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_220: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_219 = Rc::new(RefCell::new((*p.borrow()).begin())));
            temporary!(__tmp_220 = Rc::new(RefCell::new((*p.borrow()).end())));
            shuffle_195(
                ParameterObject::bind(__tmp_219.as_pointer()),
                ParameterObject::bind(__tmp_220.as_pointer()),
                LvalueRef::bind(rng.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_221: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_222: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_221 = Rc::new(RefCell::new((*p.borrow()).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_222 = Rc::new(RefCell::new((*p.borrow()).end()))))
                .bind_parameter_object();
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
    {
        temporary!(__tmp_225: Value<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_224: Value<std_chrono_duration_long__std_ratio_1__1000000000__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_223: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_223 = Rc::new(RefCell::new(
                    ({
                        std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                            temporary!(
                                __tmp_224 = Rc::new(RefCell::new({
                                    temporary!(
                                        __tmp_225 = Rc::new(RefCell::new({
                                            std_chrono_steady_clock::now()
                                        }))
                                    );
                                    operator_sub_48(
                                        LvalueRef::bind(__tmp_225.as_pointer()),
                                        LvalueRef::bind(start.as_pointer()),
                                    )
                                }))
                            ),
                        ))
                    }) > 0_i64
                ))
            );
            print_182(
                LvalueRef::bind(p.as_pointer()),
                LvalueRef::bind(__tmp_223.as_pointer()),
            )
        }
    };
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..20).map(|_| 0_i8).collect::<Box<[i8]>>()));
    libcc2rs::c_fscanf(
        libcc2rs::c_stdin(),
        Ptr::<i8>::from_string_literal(b"%19s"),
        &Box::<[VaArg]>::from([(buf.decay()).into()]),
    );
    let mut k: i32 = 0_i32;
    {
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.extract(&mut k));
    };
    assert!({ (*libcc2rs::cin().upgrade().deref()).is_failed() });
    fprintf!(libcc2rs::c_stderr(), b"dbg\n");
    0
}
pub fn advance_by_196(it: LvalueRef<Ptr<i8>>, mut n: i64, _a2: RandomAccessIteratorTag) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let _ptr = it.clone();
        _ptr.write(_ptr.read() + n)
    };
}
pub fn advance_by_197(it: LvalueRef<Ptr<i32>>, mut n: i64, _a2: RandomAccessIteratorTag) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let _ptr = it.clone();
        _ptr.write(_ptr.read() + n)
    };
}
pub fn advance_by_198(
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
pub fn advance_199(it: LvalueRef<Ptr<i8>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_196(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_200(it: LvalueRef<Ptr<i32>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_197(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_201(it: LvalueRef<RandomAccessIterator<i8>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_198(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn distance_between_202(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return (last - first) as i64 as isize;
}
pub fn distance_between_203(
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return (last - first) as i64 as isize;
}
pub fn distance_between_204(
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
pub fn distance_135(mut first: Ptr<i8>, mut last: Ptr<i8>) -> isize {
    return { distance_between_202(first, last, RandomAccessIteratorTag) };
}
pub fn distance_136(mut first: Ptr<i32>, mut last: Ptr<i32>) -> isize {
    return { distance_between_203(first, last, RandomAccessIteratorTag) };
}
pub fn distance_137(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_226: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_227: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_226,
                Constructor::construct(
                    __tmp_226.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_227,
                Constructor::construct(
                    __tmp_227.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_204(
                ParameterObject::bind(__tmp_226.as_pointer()),
                ParameterObject::bind(__tmp_227.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn next_130(it: Ptr<i8>, mut n: isize) -> Ptr<i8> {
    let it: Value<Ptr<i8>> = Rc::new(RefCell::new(it));
    {
        advance_199(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn next_132(it: Ptr<i32>, mut n: isize) -> Ptr<i32> {
    let it: Value<Ptr<i32>> = Rc::new(RefCell::new(it));
    {
        advance_200(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn next_134(
    __return: Ptr<RandomAccessIterator<i8>>,
    it: ParameterObject<RandomAccessIterator<i8>>,
    mut n: isize,
) {
    let it = it.as_pointer();
    {
        advance_201(LvalueRef::bind((it).clone()), n as i64)
    };
    Constructor::construct(__return.clone(), (((it).clone()).bind_rvalue(),));
    return;
}
pub fn iter_swap_205(
    a: ParameterObject<RandomAccessIterator<i8>>,
    b: ParameterObject<RandomAccessIterator<i8>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn iter_swap_206(
    a: ParameterObject<RandomAccessIterator<i32>>,
    b: ParameterObject<RandomAccessIterator<i32>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn reverse_184(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
        if Cpp17EqualityComparable::is_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            return;
        }
        {
            temporary!(__tmp_228: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_229: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_228,
                    Constructor::construct(
                        __tmp_228.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_229,
                    Constructor::construct(
                        __tmp_229.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                iter_swap_205(
                    ParameterObject::bind(__tmp_228.as_pointer()),
                    ParameterObject::bind(__tmp_229.as_pointer()),
                )
            }
        };
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn heap_rise_207(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i32>)>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<(Value<i32>, Value<i32>)>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            (*comp.borrow())
                .spec::<fn(
                    LvalueRef<Const<(Value<i32>, Value<i32>)>>,
                    LvalueRef<Const<(Value<i32>, Value<i32>)>>,
                ) -> bool>(0)
                .call(
                    LvalueRef::bind({
                        let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }),
                    LvalueRef::bind((value).clone()),
                )
        }) {
            break;
        }
        match ({
            let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        },)
        {
            (__tmp_230,) => MoveAssignable::move_assign(
                ({
                    let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_lvalue(),
                ((__tmp_230).clone()).bind_rvalue(),
            )
            .as_pointer(),
        };
        hole = parent;
    }
    MoveAssignable::move_assign(
        ({
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        })
        .bind_lvalue(),
        ((value).clone()).bind_rvalue(),
    )
    .as_pointer();
}
pub fn push_heap_42(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i32>)>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        object!(value, (Value<i32>, Value<i32>), |value| {
            Constructor::construct(
                value.clone(),
                (({
                    let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .bind_rvalue(),),
            )
        });
        {
            temporary!(__tmp_231: Value<RandomAccessIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_231,
                    Constructor::construct(
                        __tmp_231.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_rise_207(
                    ParameterObject::bind(__tmp_231.as_pointer()),
                    (n - 1_isize) as i64,
                    (n - n) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    { (*comp.borrow()).copy_from() },
                )
            }
        };
    }
}
pub fn iota_194(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(value);
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn __lg_189(mut n: i32) -> i32 {
    return 63 - (n as u64).leading_zeros() as i32;
}
pub fn __gcd_190(mut m: i32, mut n: i32) -> i32 {
    'loop_: while n != 0 {
        let mut rest: i32 = m % n;
        m = n;
        n = rest;
    }
    return m;
}
pub fn shuffle_195(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let g = g.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        return;
    }
    let mut size: u64 = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    }) as u64;
    let mut generated : u64 = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } ) as u64 ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   ) ;
    let mut i: u64 = 1_u64;
    if (generated).wrapping_div(size) >= size {
        if (size).wrapping_rem(2_u64) == 0_u64 {
            let mut j: u64 = { __random_up_to_2(LvalueRef::bind((g).clone()), 1_u64) };
            {
                temporary!(__tmp_232: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_233: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_232, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_232.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_233, {
                        let __n: Value<isize> = Rc::new(RefCell::new(j as isize));
                        Addition::addition(
                            __tmp_233.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_206(
                        ParameterObject::bind(__tmp_232.as_pointer()),
                        ParameterObject::bind(__tmp_233.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
        }
        'loop_: while i < size {
            let mut x: u64 = {
                __random_up_to_2(
                    LvalueRef::bind((g).clone()),
                    (((i).wrapping_add(1_u64)).wrapping_mul((i).wrapping_add(2_u64)))
                        .wrapping_sub(1_u64),
                )
            };
            {
                temporary!(__tmp_234: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_235: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_234, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_234.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_235, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ((x).wrapping_div((i).wrapping_add(2_u64))) as isize,
                        ));
                        Addition::addition(
                            __tmp_235.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_206(
                        ParameterObject::bind(__tmp_234.as_pointer()),
                        ParameterObject::bind(__tmp_235.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
            {
                temporary!(__tmp_236: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_237: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_236, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_236.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_237, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ((x).wrapping_rem((i).wrapping_add(1_u64))) as isize,
                        ));
                        Addition::addition(
                            __tmp_237.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_206(
                        ParameterObject::bind(__tmp_236.as_pointer()),
                        ParameterObject::bind(__tmp_237.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
        }
        return;
    }
    'loop_: while i < size {
        'for_body: {
            {
                temporary!(__tmp_238: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_239: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_238, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_238.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_239, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ({ __random_up_to_2(LvalueRef::bind((g).clone()), i) }) as isize,
                        ));
                        Addition::addition(
                            __tmp_239.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_206(
                        ParameterObject::bind(__tmp_238.as_pointer()),
                        ParameterObject::bind(__tmp_239.as_pointer()),
                    )
                }
            };
        }
        i.prefix_inc();
    }
}
pub fn allocator_allocate_208(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<f64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_209(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_210(
    self_: LvalueRef<CxxAllocator<mint>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<mint> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<mint> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_211(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_212(
    self_: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_filesystem_path> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_filesystem_path> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_213(
    self_: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_allocate_214(
    self_: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<(Value<i32>, Value<Vec<i8>>)> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<(Value<i32>, Value<Vec<i8>>)> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_215(
    self_: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<(Value<i32>, Value<i32>)> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<(Value<i32>, Value<i32>)> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_216(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_217(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<bool> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_218(
    self_: LvalueRef<CxxAllocator<i8>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i8> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i8> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_219(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_220(
    self_: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_221(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_state> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std___cpp2rust_regex_state> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_222(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_matcher_std_regex_traits_char__> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_allocate_223(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_allocate_224(
    self_: LvalueRef<CxxAllocator<u64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_225(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_226(
    self_: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_sub_match_const_char_ptr_> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_sub_match_const_char_ptr_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_227(
    self_: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_sub_match_const_wchar_t_ptr_> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_sub_match_const_wchar_t_ptr_> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_228(
    self_: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_229(
    self_: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_230(
    self_: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}pub fn allocator_allocate_231 ( self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >, mut n : usize , mut _a2 : AnyPtr , ) -> Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >{
    let self_ = self_.as_pointer();
    return <CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_allocate_232(
    self_: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_233(
    self_: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    > as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}pub fn allocator_allocate_234 ( self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >, mut n : usize , mut _a2 : AnyPtr , ) -> Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >{
    let self_ = self_.as_pointer();
    return <CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_max_size_235(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub fn allocator_max_size_236(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_237(_a0: LvalueRef<Const<CxxAllocator<mint>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_max_size_238(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_239(_a0: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_240(
    _a0: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(16usize as u64)
        as usize;
}
pub fn allocator_max_size_241(
    _a0: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_max_size_242(
    _a0: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_243(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub fn allocator_max_size_244(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub fn allocator_max_size_245(_a0: LvalueRef<Const<CxxAllocator<i8>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i8>() as u64) as usize;
}
pub fn allocator_max_size_246(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_247(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_248(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_max_size_249(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(184usize as u64)
        as usize;
}
pub fn allocator_max_size_250(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(184usize as u64)
        as usize;
}
pub fn allocator_max_size_251(_a0: LvalueRef<Const<CxxAllocator<u64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u64>() as u64) as usize;
}
pub fn allocator_max_size_252(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub fn allocator_max_size_253(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_254(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_255(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_256(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_257(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_258(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_259(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_max_size_260(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_max_size_261(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_construct_262(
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
pub fn allocator_construct_263(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    mut object: Ptr<(Value<i32>, Value<i32>)>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<i32>, Value<i32>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_264(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    mut object: Ptr<(Value<i32>, Value<i32>)>,
    args: LvalueRef<Const<(Value<i32>, Value<i32>)>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<i32>, Value<i32>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_construct_265(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(0_u32);
        __p
    };
}
pub fn allocator_construct_266(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_267(
    _a0: LvalueRef<CxxAllocator<i8>>,
    mut object: Ptr<i8>,
    args: LvalueRef<Const<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_268(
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
pub fn allocator_construct_269(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: Ptr<u32>,
    args: LvalueRef<Const<u32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_270(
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
pub fn allocator_construct_271(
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
pub fn allocator_construct_272(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    args: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __p.clone(),
            LvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_273(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: Ptr<std___cpp2rust_regex_state>,
    args: LvalueRef<Const<std___cpp2rust_regex_state>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std___cpp2rust_regex_state>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_274(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
    args: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_regex_matcher_std_regex_traits_char__>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_275(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
    args: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>();
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_3(
            __p.clone(),
            LvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_276(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: Ptr<i64>,
    args: LvalueRef<Const<i64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_277(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: Ptr<std_sub_match_const_char_ptr_>,
    args: LvalueRef<Const<std_sub_match_const_char_ptr_>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_sub_match_const_char_ptr_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_278(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: Ptr<std_sub_match_const_wchar_t_ptr_>,
    args: LvalueRef<Const<std_sub_match_const_wchar_t_ptr_>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_sub_match_const_wchar_t_ptr_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_279(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object: Ptr<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    args: LvalueRef<
        Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_280(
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
pub fn allocator_construct_281(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: Ptr<std_filesystem_path>,
    args: LvalueRef<Const<std_filesystem_path>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_filesystem_path>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_282(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: Ptr<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    args: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std_shared_ptr_std_filesystem___cpp2rust_directory_>();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
            __p.clone(),
            LvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_283(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    args: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_construct_284(_a0: LvalueRef<CxxAllocator<mint>>, mut object: Ptr<mint>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<mint>();
        mint::constructor_1(__p.clone(), 0_i64);
        __p
    };
}
pub fn allocator_construct_285(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_construct_286(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_287(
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
pub fn allocator_construct_288(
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
pub fn allocator_construct_289(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: Ptr<u32>,
    args: RvalueRef<u32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_290(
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
pub fn allocator_construct_291(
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
pub fn allocator_construct_292(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_293(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: Ptr<std___cpp2rust_regex_state>,
    args: RvalueRef<std___cpp2rust_regex_state>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std___cpp2rust_regex_state>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_294(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
    args: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_regex_matcher_std_regex_traits_char__>();
        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_4(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_295(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
    args: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>();
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_4(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_296(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: Ptr<i64>,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_297(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: Ptr<std_sub_match_const_char_ptr_>,
    args: RvalueRef<std_sub_match_const_char_ptr_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_sub_match_const_char_ptr_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_298(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: Ptr<std_sub_match_const_wchar_t_ptr_>,
    args: RvalueRef<std_sub_match_const_wchar_t_ptr_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_sub_match_const_wchar_t_ptr_>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_299(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object: Ptr<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    args: RvalueRef<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_300(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: Ptr<std_filesystem_path>,
    args: RvalueRef<std_filesystem_path>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<std_filesystem_path>();
        std_filesystem_path::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_301(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: Ptr<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    args: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<std_shared_ptr_std_filesystem___cpp2rust_directory_>();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_302(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<i32>, Value<Vec<i8>>)>,
    args: RvalueRef<(Value<i32>, Value<Vec<i8>>)>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<(Value<i32>, Value<Vec<i8>>)>();
        Constructor::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_303(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture >();
        (__p.clone()).write(<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture >::default() ) ;
        __p
    };
}
pub fn allocator_construct_304(_a0: LvalueRef<CxxAllocator<i64>>, mut object: Ptr<i64>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(0_i64);
        __p
    };
}
pub fn allocator_construct_305(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_306(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_307(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture >();
        (__p.clone()).write(<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture >::default() ) ;
        __p
    };
}
pub fn allocator_construct_308(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_309(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame>,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_310(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >();
        (__p.clone()).write(<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >::default() ) ;
        __p
    };
}
pub fn allocator_construct_311(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
    args: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_312(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >,
    args: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_313(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    args: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_314(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    args: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_315(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    args: RvalueRef<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_316(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
    args: RvalueRef<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_317(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
    args: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_318(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >,
    args: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_destroy_319(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_320(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_321(_a0: LvalueRef<CxxAllocator<mint>>, mut object: Ptr<mint>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_322(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_323(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: Ptr<std_filesystem_path>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_324(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: Ptr<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
) {
    let _a0 = _a0.as_pointer();
    {
        <std_shared_ptr_std_filesystem___cpp2rust_directory_ as Destructible>::destroy(
            LvalueRef::bind((object).clone()),
        )
    };
}
pub fn allocator_destroy_325(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<Vec<i8>>)>>,
    mut object: Ptr<(Value<i32>, Value<Vec<i8>>)>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_326(
    _a0: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    mut object: Ptr<(Value<i32>, Value<i32>)>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_327(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_328(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_329(_a0: LvalueRef<CxxAllocator<i8>>, mut object: Ptr<i8>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_330(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_331(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
) {
    let _a0 = _a0.as_pointer();
    {
        <std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ as Destructible>::destroy ( LvalueRef::bind((object ).clone()) , )
    };
}
pub fn allocator_destroy_332(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: Ptr<std___cpp2rust_regex_state>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_333(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_334(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: Ptr<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_335(_a0: LvalueRef<CxxAllocator<u64>>, mut object: Ptr<u64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_336(_a0: LvalueRef<CxxAllocator<i64>>, mut object: Ptr<i64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_337(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: Ptr<std_sub_match_const_char_ptr_>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_338(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: Ptr<std_sub_match_const_wchar_t_ptr_>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_339(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object: Ptr<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_340(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_341(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_342(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_343(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: Ptr<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_344(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object: Ptr<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_345(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : Ptr< std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >,
) {
    let _a0 = _a0.as_pointer();
}
pub fn array_begin_191(self_: LvalueRef<Box<[Box<[i32]>]>>) -> Ptr<Box<[i32]>> {
    let self_ = self_.as_pointer();
    return self_.decay();
}
pub fn array_end_192(self_: LvalueRef<Box<[Box<[i32]>]>>) -> Ptr<Box<[i32]>> {
    let self_ = self_.as_pointer();
    return (self_.decay()).offset((2_u64) as isize);
}
pub fn allocator_operator_EqualEqual_346(
    _a0: LvalueRef<Const<CxxAllocator<i8>>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_347(
    _a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_348(
    _a0: LvalueRef<Const<CxxAllocator<u32>>>,
    _a1: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_349(
    _a0: LvalueRef<Const<CxxAllocator<bool>>>,
    _a1: LvalueRef<Const<CxxAllocator<bool>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_350(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_351(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_352(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_353(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_354(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_355(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_356(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_357(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_358(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_359(
    _a0: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_360(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_361(
    _a0: LvalueRef<Const<CxxAllocator<i64>>>,
    _a1: LvalueRef<Const<CxxAllocator<i64>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_362(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_363(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn basic_string_construct_99(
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
                let mut __tmp_240 = {
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .const_cast()
                        .read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_240);
                    (*__b0).push(0)
                })
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_swap_148(self_: LvalueRef<Vec<i8>>, other: LvalueRef<Vec<i8>>) {
    let self_ = self_.as_pointer();
    let other = other.as_pointer();
    swap(
        ((self_).clone()).bind_lvalue(),
        ((other).clone()).bind_lvalue(),
    );
}
pub fn basic_string_construct_146(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_241 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_242 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __v = Vec::with_capacity((__tmp_242) + 1);
        (__tmp_241).with_slice(__tmp_242, |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_operator_PlusEqual_147(
    self_: LvalueRef<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        let mut __tmp_243 = {
            {
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let mut __tmp_244 = {
            {
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            }
        };
        let __s = (__tmp_243).with_slice(__tmp_244, |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn char_traits_eq_9(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_eq_11(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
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
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<i32>)>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
        p: Ptr<(Value<i32>, Value<i32>)>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new(args_2.read())),
                Rc::new(RefCell::new(args_3.read())),
            ));
            __p
        });
    }
}
impl Swappable for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type IndirectionResult = LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    >;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    > {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_8(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        Self::operator_post_inc_9(LvalueRef::bind((a).clone()), __return.clone(), 0);
    }
}
impl Swappable for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type IndirectionResult = LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    >;
    fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    > {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_8(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        Self::operator_post_inc_9(LvalueRef::bind((a).clone()), __return.clone(), 0);
    }
}
impl Swappable for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type IndirectionResult = LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >> { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); Self :: operator_post_inc_9 ( LvalueRef::bind((a ).clone()) , __return.clone() , 0 , ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for mint {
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
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( { ( *args.upgrade().deref()  ).clone() } ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_shared_ptr_std_filesystem___cpp2rust_directory_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<()> for mint {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        mint::constructor_1(__return.clone(), 0_i64);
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
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::constructor_6(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_filesystem_path::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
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
pub struct std_is_array_std_filesystem_filesystem_error___state_ {}
libcc2rs::foreign_struct!(std_is_array_std_filesystem_filesystem_error___state_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_array_std_filesystem___cpp2rust_directory_ {}
libcc2rs::foreign_struct!(std_is_array_std_filesystem___cpp2rust_directory_);
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::move_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_const_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = npos_12.with(|_| ());
    let _ = npos_18.with(|_| ());
    let _ = npos_20.with(|_| ());
    let _ = num_36.with(|_| ());
    let _ = den_38.with(|_| ());
    let _ = num_40.with(|_| ());
    let _ = den_41.with(|_| ());
    let _ = is_steady_50.with(|_| ());
    let _ = is_steady_51.with(|_| ());
    let _ = is_steady_52.with(|_| ());
    let _ = icase_67.with(|_| ());
    let _ = collate_68.with(|_| ());
    let _ = ECMAScript_69.with(|_| ());
    let _ = __multiline_70.with(|_| ());
    let _ = match_default_72.with(|_| ());
    let _ = match_not_bol_73.with(|_| ());
    let _ = match_not_eol_74.with(|_| ());
    let _ = match_not_bow_75.with(|_| ());
    let _ = match_not_eow_76.with(|_| ());
    let _ = match_not_null_77.with(|_| ());
    let _ = match_continuous_78.with(|_| ());
    let _ = match_prev_avail_79.with(|_| ());
    let _ = format_default_80.with(|_| ());
    let _ = upper_86.with(|_| ());
    let _ = lower_87.with(|_| ());
    let _ = alpha_88.with(|_| ());
    let _ = digit_89.with(|_| ());
    let _ = xdigit_90.with(|_| ());
    let _ = space_91.with(|_| ());
    let _ = print_92.with(|_| ());
    let _ = graph_93.with(|_| ());
    let _ = cntrl_94.with(|_| ());
    let _ = punct_95.with(|_| ());
    let _ = alnum_96.with(|_| ());
    let _ = blank_97.with(|_| ());
    let _ = underscore_98.with(|_| ());
    let _ = preferred_separator_138.with(|_| ());
    let _ = P_185.with(|_| ());
}
