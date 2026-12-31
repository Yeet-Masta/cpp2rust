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
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {
    pub fn constructor_2(this: Ptr<Self>, mut base: Ptr<i8>) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        let mut position: Ptr<i8> = this.with(|__s| __s.base_.clone());
        position.prefix_dec();
        return LvalueRef::bind(position);
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_const_char_ptr_> {
        let this = this.as_pointer();
        field!(this, base_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
}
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false__ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true__ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_const_char_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_const_char_ptr_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_reverse_iterator_const_char_ptr_::base(LvalueRef::bind((a).clone())) }) }
        != { ({ std_reverse_iterator_const_char_ptr_::base(LvalueRef::bind((b).clone())) }) });
}
pub fn operator_sub_1(
    a: LvalueRef<Const<std_reverse_iterator_const_char_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_const_char_ptr_>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return ((({ std_reverse_iterator_const_char_ptr_::base(LvalueRef::bind((b).clone())) })
        - ({ std_reverse_iterator_const_char_ptr_::base(LvalueRef::bind((a).clone())) }))
        as i64 as isize);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_view_char__std_char_traits_char___ {}
impl std_equal_to_std_basic_string_view_char__std_char_traits_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ operator_eq_2(a.read(), b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_view_char__std_char_traits_char___ {}
impl std_less_std_basic_string_view_char__std_char_traits_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ operator_lt_3(a.read(), b.read()) });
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
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> >>, args: LvalueRef<Const<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_2_2(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_6 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> >>, args: RvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> >>, args: LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> >>, args: RvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_10(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_view_char__std_char_traits_char__>,
                Value<i32>,
            )>,
        >,
    >,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_11(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_view_char__std_char_traits_char__>,
                Value<i32>,
            )>,
        >,
    >,
    mut object : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_12(
    __return: Ptr<
        CxxAllocator<(
            Value<std_basic_string_view_char__std_char_traits_char__>,
            Value<i32>,
        )>,
    >,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_view_char__std_char_traits_char__>,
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
pub fn __cpp2rust_same_allocator_13(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_view_char__std_char_traits_char__>,
                Value<i32>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_view_char__std_char_traits_char__>,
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
pub fn __cpp2rust_takes_memory_14(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_view_char__std_char_traits_char__>,
                Value<i32>,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_view_char__std_char_traits_char__>,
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
pub fn __cpp2rust_move_allocator_15(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_view_char__std_char_traits_char__>,
            Value<i32>,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_view_char__std_char_traits_char__>,
            Value<i32>,
        )>,
    >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_16(
    allocator: LvalueRef<
        CxxAllocator<(
            Value<std_basic_string_view_char__std_char_traits_char__>,
            Value<i32>,
        )>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<(
                Value<std_basic_string_view_char__std_char_traits_char__>,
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
pub struct std_hash_std_basic_string_char__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_view_char__std_char_traits_char___ {}
impl std_hash_std_basic_string_view_char__std_char_traits_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> usize {
        let this = this.const_cast();
        let chars = chars.const_cast();
        return {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash(
                (&(*temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        let mut __tmp_1 = {
                            ({
                                std_basic_string_view_char__std_char_traits_char__::data(
                                    LvalueRef::bind((chars).clone()),
                                )
                            })
                        };
                        let mut __tmp_2 = {
                            ({
                                std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind((chars).clone()),
                                )
                            })
                        };
                        let mut __v = Vec::with_capacity((__tmp_2) + 1);
                        (__tmp_1).with_slice((__tmp_2), |__s| __v.extend_from_slice(__s));
                        __v.push(0);
                        __v
                    }))
                )
                .upgrade()
                .deref())),
            )
        };
    }
}
libcc2rs::shared_static!(
    pub static npos_17: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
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
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(
            ({ std_basic_string_view_char__std_char_traits_char__::__length((chars).clone()) }),
        );
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this
            .with(|__s| __s.data_.clone())
            .offset((this.with(|__s| __s.size_)) as isize);
    }
    pub fn rbegin(this: LvalueRef<Const<Self>>) -> std_reverse_iterator_const_char_ptr_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_reverse_iterator_const_char_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_const_char_ptr_::constructor_2(
                __v.as_pointer(),
                ({
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        this.clone(),
                    ))
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend(this: LvalueRef<Const<Self>>) -> std_reverse_iterator_const_char_ptr_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_reverse_iterator_const_char_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_const_char_ptr_::constructor_2(
                __v.as_pointer(),
                ({
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        this.clone(),
                    ))
                }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.size_) == 0_usize);
    }
    pub fn at(this: LvalueRef<Const<Self>>, mut pos: usize) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        if (pos >= this.with(|__s| __s.size_)) {
            std::process::abort();
        }
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((pos) as isize));
    }
    pub fn front(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((0) as isize));
    }
    pub fn back(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            this.with(|__s| __s.data_.clone())
                .offset(((this.with(|__s| __s.size_)).wrapping_sub(1_usize)) as isize),
        );
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn remove_prefix(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        {
            let _ptr = field!(this, data_);
            _ptr.write(_ptr.read() + n)
        };
        field!(this, size_).write({ (this.with(|__s| __s.size_)).wrapping_sub(n) });
    }
    pub fn remove_suffix(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write({ (this.with(|__s| __s.size_)).wrapping_sub(n) });
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        if (pos > this.with(|__s| __s.size_)) {
            std::process::abort();
        }
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                this.with(|__s| __s.data_.clone()).offset((pos) as isize),
                if (n < (this.with(|__s| __s.size_)).wrapping_sub(pos)) {
                    n
                } else {
                    (this.with(|__s| __s.size_)).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn compare_28(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_18(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_18(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (this.with(|__s| __s.size_) < other.size_) {
            -1_i32
        } else {
            if (this.with(|__s| __s.size_) > other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub fn compare_30(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        other: std_basic_string_view_char__std_char_traits_char__,
        mut other_pos: usize,
        mut other_n: usize,
    ) -> i32 {
        let this = this.const_cast();
        let other: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(other));
        return {
            temporary!(__tmp_3: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_basic_string_view_char__std_char_traits_char__::compare_28(
                    LvalueRef::bind(temporary!(
                        __tmp_3 = Rc::new(RefCell::new(
                            ({
                                std_basic_string_view_char__std_char_traits_char__::substr(
                                    LvalueRef::bind(this.clone()),
                                    pos,
                                    n,
                                )
                            })
                        ))
                    )),
                    ({
                        std_basic_string_view_char__std_char_traits_char__::substr(
                            LvalueRef::bind(other.as_pointer()),
                            other_pos,
                            other_n,
                        )
                    }),
                )
            })
        };
    }
    pub fn find_43(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        'loop_: while (pos <= this.with(|__s| __s.size_))
            && (other.size_ <= (this.with(|__s| __s.size_)).wrapping_sub(pos))
        {
            'for_body: {
                if ({
                    std_basic_string_view_char__std_char_traits_char__::__has_at(
                        LvalueRef::bind(this.clone()),
                        pos,
                        (other).clone(),
                    )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub fn find_44(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        'loop_: while (pos < this.with(|__s| __s.size_)) {
            'for_body: {
                if ({
                    char_traits_eq_19(
                        LvalueRef::bind(this.with(|__s| __s.data_.clone()).offset((pos) as isize)),
                        LvalueRef::bind(c.as_pointer()),
                    )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub fn find_46(this: LvalueRef<Const<Self>>, mut chars: Ptr<i8>, mut pos: usize) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_view_char__std_char_traits_char__::find_43(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        (chars).clone(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                pos,
            )
        });
    }
    pub fn rfind_47(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        if (other.size_ > this.with(|__s| __s.size_)) {
            return (18446744073709551615 as usize);
        }
        let mut last: usize = (this.with(|__s| __s.size_)).wrapping_sub(other.size_);
        {
            let mut i: usize = if (pos < last) {
                (pos).wrapping_add(1_usize)
            } else {
                (last).wrapping_add(1_usize)
            };
            'loop_: while (i > 0_usize) {
                'for_body: {
                    if ({
                        std_basic_string_view_char__std_char_traits_char__::__has_at(
                            LvalueRef::bind(this.clone()),
                            (i).wrapping_sub(1_usize),
                            (other).clone(),
                        )
                    }) {
                        return (i).wrapping_sub(1_usize);
                    }
                }
                i.prefix_dec();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub fn rfind_48(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        return ({
            std_basic_string_view_char__std_char_traits_char__::rfind_47(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (c.as_pointer()),
                        1_usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                pos,
            )
        });
    }
    pub fn rfind_50(this: LvalueRef<Const<Self>>, mut chars: Ptr<i8>, mut pos: usize) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_view_char__std_char_traits_char__::rfind_47(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        (chars).clone(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                pos,
            )
        });
    }
    pub fn find_first_of_51(
        this: LvalueRef<Const<Self>>,
        chars: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(chars));
        {
            let mut i: usize = pos;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    if ({
                        std_basic_string_view_char__std_char_traits_char__::__has(
                            LvalueRef::bind(chars.as_pointer()),
                            (elem!(this.with(|__s| __s.data_.clone()), i).read()),
                        )
                    }) {
                        return i;
                    }
                }
                i.prefix_inc();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub fn find_first_of_54(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i8>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_view_char__std_char_traits_char__::find_first_of_51(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        (chars).clone(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                pos,
            )
        });
    }
    pub fn find_first_not_of_55(
        this: LvalueRef<Const<Self>>,
        chars: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(chars));
        {
            let mut i: usize = pos;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    if !({
                        std_basic_string_view_char__std_char_traits_char__::__has(
                            LvalueRef::bind(chars.as_pointer()),
                            (elem!(this.with(|__s| __s.data_.clone()), i).read()),
                        )
                    }) {
                        return i;
                    }
                }
                i.prefix_inc();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub fn find_first_not_of_58(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i8>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_view_char__std_char_traits_char__::find_first_not_of_55(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        (chars).clone(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                pos,
            )
        });
    }
    pub fn find_last_of_59(
        this: LvalueRef<Const<Self>>,
        chars: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(chars));
        let mut i: usize = if (pos < this.with(|__s| __s.size_)) {
            (pos).wrapping_add(1_usize)
        } else {
            this.with(|__s| __s.size_)
        };
        'loop_: while (i > 0_usize) {
            'for_body: {
                if ({
                    std_basic_string_view_char__std_char_traits_char__::__has(
                        LvalueRef::bind(chars.as_pointer()),
                        (elem!(
                            this.with(|__s| __s.data_.clone()),
                            (i).wrapping_sub(1_usize)
                        )
                        .read()),
                    )
                }) {
                    return (i).wrapping_sub(1_usize);
                }
            }
            i.prefix_dec();
        }
        return (18446744073709551615 as usize);
    }
    pub fn find_last_of_62(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i8>,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_view_char__std_char_traits_char__::find_last_of_59(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        (chars).clone(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                pos,
            )
        });
    }
    pub fn find_last_not_of_63(
        this: LvalueRef<Const<Self>>,
        chars: std_basic_string_view_char__std_char_traits_char__,
        mut pos: usize,
    ) -> usize {
        let this = this.const_cast();
        let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(chars));
        let mut i: usize = if (pos < this.with(|__s| __s.size_)) {
            (pos).wrapping_add(1_usize)
        } else {
            this.with(|__s| __s.size_)
        };
        'loop_: while (i > 0_usize) {
            'for_body: {
                if !({
                    std_basic_string_view_char__std_char_traits_char__::__has(
                        LvalueRef::bind(chars.as_pointer()),
                        (elem!(
                            this.with(|__s| __s.data_.clone()),
                            (i).wrapping_sub(1_usize)
                        )
                        .read()),
                    )
                }) {
                    return (i).wrapping_sub(1_usize);
                }
            }
            i.prefix_dec();
        }
        return (18446744073709551615 as usize);
    }
    pub fn find_last_not_of_64(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        return ({
            std_basic_string_view_char__std_char_traits_char__::find_last_not_of_63(
                LvalueRef::bind(this.clone()),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        __v.as_pointer(),
                        (c.as_pointer()),
                        1_usize,
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                pos,
            )
        });
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_4: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_4 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_19(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_4.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __has(this: LvalueRef<Const<Self>>, c: i8) -> bool {
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    if ({
                        char_traits_eq_19(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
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
    fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> bool {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < other.size_) {
                'for_body: {
                    if !({
                        char_traits_eq_19(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone())
                                    .offset(((pos).wrapping_add(i)) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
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
}
pub fn operator_eq_2(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_eq_20(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_eq_21(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_ne_22(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return !({ operator_eq_2(a, b) });
}
pub fn operator_ne_23(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return !({ operator_eq_2(a, b) });
}
pub fn operator_lt_3(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    return (({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            b,
        )
    }) < 0);
}
pub fn operator_lt_24(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    return (({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            b,
        )
    }) < 0);
}
pub fn operator_gt_25(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    return (({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            b,
        )
    }) > 0);
}
pub fn operator_ge_26(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    return (({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            b,
        )
    }) >= 0);
}
pub fn operator_shl_27(
    out: LvalueRef<Stream>,
    chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(chars));
    return LvalueRef::bind({
        let mut __tmp_5 = {
            {
                let mut __tmp_6 = {
                    ({
                        std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                            chars.as_pointer(),
                        ))
                    })
                };
                let mut __tmp_7 = {
                    ({
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            chars.as_pointer(),
                        ))
                    })
                };
                let mut __v = Vec::with_capacity((__tmp_7) + 1);
                (__tmp_6).with_slice((__tmp_7), |__s| __v.extend_from_slice(__s));
                __v.push(0);
                __v
            }
        };
        out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_5))));
        (out).clone()
    });
}
pub fn operator_literal_sv_28(
    mut chars: Ptr<i8>,
    mut n: usize,
) -> std_basic_string_view_char__std_char_traits_char__ {
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            (chars).clone(),
            n,
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_ {}
impl std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_ {
    pub fn key(
        value: LvalueRef<
            Const<(
                Value<std_basic_string_view_char__std_char_traits_char__>,
                Value<i32>,
            )>,
        >,
    ) -> LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_11 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub  fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(((*key.upgrade().deref()) ).clone() ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32 ) ;
} ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(56)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(24)]
    pub value: (
        Value<std_basic_string_view_char__std_char_traits_char__>,
        Value<i32>,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) } }
pub fn __cpp2rust_tree_next_29(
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
pub fn __cpp2rust_tree_previous_30(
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
pub fn __cpp2rust_tree_replace_31(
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
pub fn __cpp2rust_tree_rotate_left_32(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_31((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_33(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_31((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_34(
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
                ({ __cpp2rust_tree_rotate_left_32((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_33((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_33((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_32((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_29 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_29 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_35(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_view_char__std_char_traits_char___,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<std_basic_string_view_char__std_char_traits_char__>,
        Value<i32>,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_view_char__std_char_traits_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::insert_42_const_struct_std_pair_const_class_std_basic_string_view_char___int__ptr_0 ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_12 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__lower_bound_79_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_8: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_8 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_35 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_8.as_pointer() ) , ) } ) } { 'for_body: { { temporary!(__tmp_9: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_view_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_30 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_34 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_10: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_10, ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_10.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_view_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} pub fn insert_42_const_struct_std_pair_const_class_std_basic_string_view_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > , mut last : Ptr< (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { temporary!(__tmp_11: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_view_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) , ) } ) } ;
first . prefix_inc () ;
} } fn __new_75_const_struct_std_pair_const_class_std_basic_string_view_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_view_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_view_char___int__value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_view_char__std_char_traits_char___,
}
impl std_map_std_basic_string_view_char___int__value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_> for std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ {  fn upcast(__p: Ptr< std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___> for std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ > ) -> Ptr< std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___>(offset_of_field!(std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___, __base))) } }
impl std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_13: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_12: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(((*((*temporary!(__tmp_13, ( { std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::try_emplace_9 ( LvalueRef::bind(this.clone()) , __tmp_13.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} pub fn try_emplace_9 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_>, Value<bool>) > , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); ( { std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::__try_emplace_12_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_class_std_basic_string_view_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_>, Value<bool>) > , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_14: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_14 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_view_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_14.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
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
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(((*key.upgrade().deref()) ).clone() ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32 ) ;
} ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(24)]
    pub value: (
        Value<std_basic_string_view_char__std_char_traits_char__>,
        Value<i32>,
    ),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ {  fn upcast(__p: Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > ) -> Ptr< std___cpp2rust_hash_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__> for std___cpp2rust_hash_link {  fn downcast(__p: Ptr< std___cpp2rust_hash_link > ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) } }
pub fn __cpp2rust_next_bucket_count_36(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_37.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_38.with(|rc| rc.borrow()[__idx0])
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
            primes_38.with(|rc| rc.borrow()[__idx0])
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > ; type Reference = LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) ; type Pointer = Ptr< (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >>; type IteratorCategory = ForwardIteratorTag ; }
pub fn operator_ne_39(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } != { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_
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
    hash_: std_hash_std_basic_string_view_char__std_char_traits_char___,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_view_char__std_char_traits_char___,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(
        Value<std_basic_string_view_char__std_char_traits_char__>,
        Value<i32>,
    )>,
}
impl std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_view_char__std_char_traits_char___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_view_char__std_char_traits_char___ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_12 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__count_81_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_15: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_15 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_ne_39 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_15.as_pointer() ) , ) } ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_69_struct_std_pair_const_class_std_basic_string_view_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_36 ( n , ) } ) ;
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
} ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__find_82_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_69_struct_std_pair_const_class_std_basic_string_view_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_69_struct_std___cpp2rust_mapped_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_69_struct_std_pair_const_class_std_basic_string_view_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_69_struct_std_pair_const_class_std_basic_string_view_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __count_81_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__find_82_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( { std_equal_to_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { count . prefix_inc () ;
link = link .with(|__s| __s . next .clone()) ;
} return count ;
} fn __find_82_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
libcc2rs::shared_static!(
    static small_37: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
libcc2rs::shared_static!(
    static primes_38: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_> for std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ {  fn upcast(__p: Ptr< std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ > ) -> Ptr< std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___> for std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_ > ) -> Ptr< std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___>(offset_of_field!(std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___, __base))) } }
impl std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_16: Value<std_hash_std_basic_string_view_char__std_char_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_17: Value<std_equal_to_std_basic_string_view_char__std_char_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_18: Value<CxxAllocator<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(<std_hash_std_basic_string_view_char__std_char_traits_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_view_char__std_char_traits_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_view_char__std_char_traits_char__ >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = ( { std_hash_std_basic_string_view_char__std_char_traits_char___ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_view_char__std_char_traits_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__find_82_class_std_basic_string_view_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_19: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node = ( { temporary!(__tmp_19 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__new_69_struct_std___cpp2rust_mapped_class_std_basic_string_view_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_19.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) } ;
( { std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
libcc2rs::shared_static!(
    pub static kName_40: Value<std_basic_string_view_char__std_char_traits_char__> = {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            __v.as_pointer(),
            Ptr::<i8>::from_string_literal(b"constant"),
        );
        __v
    };
);
const _: () = assert!(true, "kName.size() == 8");
pub fn count_41(text: std_basic_string_view_char__std_char_traits_char__, mut c: i8) -> usize {
    let text: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(text));
    let mut n: usize = 0_usize;
    {
        let __begin1: Value<Ptr<i8>> = Rc::new(RefCell::new(
            ({
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    text.as_pointer(),
                ))
            }),
        ));
        let __end1: Value<Ptr<i8>> = Rc::new(RefCell::new(
            ({
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    text.as_pointer(),
                ))
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i8 = ((*__begin1.borrow()).read());
            n = { (n).wrapping_add((((x as i32) == (c as i32)) as usize)) };
        }
    }
    return n;
}
pub fn views_42() {
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello world")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    let view: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(
        ({ basic_string_convert_43(LvalueRef::bind(text.as_pointer())) }),
    ));
    assert!(
        ((({
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                view.as_pointer(),
            ))
        }) == 11_usize)
            && ({
                operator_eq_20({ (*view.borrow()).clone() }, {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"hello world"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            })
            && (!({
                std_basic_string_view_char__std_char_traits_char__::empty(LvalueRef::bind(
                    view.as_pointer(),
                ))
            })))
    );
    assert!(
        ((({
            count_41(
                ({ basic_string_convert_43(LvalueRef::bind(text.as_pointer())) }),
                ('o' as i8),
            )
        }) == 2_usize)
            && (({
                count_41(
                    {
                        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_basic_string_view_char__std_char_traits_char__::constructor_4(
                            __v.as_pointer(),
                            Ptr::<i8>::from_string_literal(b"ooo"),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    ('o' as i8),
                )
            }) == 3_usize))
    );
    (*text.borrow_mut())[0_usize] = ('j' as i8);
    assert!(
        ((((({
            std_basic_string_view_char__std_char_traits_char__::front(LvalueRef::bind(
                view.as_pointer(),
            ))
        })
        .const_cast()
        .read()) as i32)
            == (('j' as i8) as i32))
            && (({
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    view.as_pointer(),
                ))
            }) == (text.decay())))
    );
    ({
        std_basic_string_view_char__std_char_traits_char__::remove_prefix(
            LvalueRef::bind(view.as_pointer()),
            1_usize,
        )
    });
    ({
        std_basic_string_view_char__std_char_traits_char__::remove_suffix(
            LvalueRef::bind(view.as_pointer()),
            2_usize,
        )
    });
    assert!(
        (({
            operator_eq_2(
                { (*view.borrow()).clone() },
                ({ operator_literal_sv_28(Ptr::<i8>::from_string_literal(b"ello wor"), 8_usize) }),
            )
        }) && (((({
            std_basic_string_view_char__std_char_traits_char__::back(LvalueRef::bind(
                view.as_pointer(),
            ))
        })
        .const_cast()
        .read()) as i32)
            == (('r' as i8) as i32))
            && (((({
                std_basic_string_view_char__std_char_traits_char__::at(
                    LvalueRef::bind(view.as_pointer()),
                    1_usize,
                )
            })
            .const_cast()
            .read()) as i32)
                == (('l' as i8) as i32)))
    );
    assert!(
        (({
            operator_eq_20(
                ({
                    std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind(view.as_pointer()),
                        5_usize,
                        (18446744073709551615 as usize),
                    )
                }),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"wor"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }) && ({
            operator_eq_20(
                ({
                    std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind(view.as_pointer()),
                        0_usize,
                        4_usize,
                    )
                }),
                {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"ello"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }))
    );
    object!(backwards, (Vec<i8>), |backwards| {
        temporary!(__tmp_20: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_20 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_44(
                backwards.clone(),
                ({
                    std_basic_string_view_char__std_char_traits_char__::rbegin(LvalueRef::bind(
                        view.as_pointer(),
                    ))
                }),
                ({
                    std_basic_string_view_char__std_char_traits_char__::rend(LvalueRef::bind(
                        view.as_pointer(),
                    ))
                }),
                LvalueRef::bind(__tmp_20.as_pointer()),
            )
        })
    });
    assert!(
        ({
            (Ptr::<i8>::from_string_literal(b"row olle")).with_c_str(|__s| {
                (*backwards.borrow())[..(*backwards.borrow()).len().saturating_sub(1)] == *__s
            })
        })
    );
}
pub fn search_45() {
    object!(
        view,
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            Ptr::<i8>::from_string_literal(b"abcabc")
        )
    );
    assert!(
        ((({
            std_basic_string_view_char__std_char_traits_char__::find_46(
                LvalueRef::bind(view.as_pointer()),
                Ptr::<i8>::from_string_literal(b"ca"),
                0_usize,
            )
        }) == 2_usize)
            && (({
                std_basic_string_view_char__std_char_traits_char__::find_44(
                    LvalueRef::bind(view.as_pointer()),
                    ('c' as i8),
                    3_usize,
                )
            }) == 5_usize))
    );
    assert!(
        ((({
            std_basic_string_view_char__std_char_traits_char__::rfind_50(
                LvalueRef::bind(view.as_pointer()),
                Ptr::<i8>::from_string_literal(b"ab"),
                (18446744073709551615 as usize),
            )
        }) == 3_usize)
            && (({
                std_basic_string_view_char__std_char_traits_char__::rfind_48(
                    LvalueRef::bind(view.as_pointer()),
                    ('a' as i8),
                    2_usize,
                )
            }) == 0_usize))
    );
    assert!(
        (({
            std_basic_string_view_char__std_char_traits_char__::find_46(
                LvalueRef::bind(view.as_pointer()),
                Ptr::<i8>::from_string_literal(b"x"),
                0_usize,
            )
        }) == (18446744073709551615 as usize))
    );
    assert!(
        ((({
            std_basic_string_view_char__std_char_traits_char__::find_first_of_54(
                LvalueRef::bind(view.as_pointer()),
                Ptr::<i8>::from_string_literal(b"xc"),
                0_usize,
            )
        }) == 2_usize)
            && (({
                std_basic_string_view_char__std_char_traits_char__::find_last_of_62(
                    LvalueRef::bind(view.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"ab"),
                    (18446744073709551615 as usize),
                )
            }) == 4_usize))
    );
    assert!(
        (({
            std_basic_string_view_char__std_char_traits_char__::find_first_not_of_58(
                LvalueRef::bind(view.as_pointer()),
                Ptr::<i8>::from_string_literal(b"ab"),
                0_usize,
            )
        }) == 2_usize)
    );
    assert!(
        (({
            std_basic_string_view_char__std_char_traits_char__::find_last_not_of_64(
                LvalueRef::bind(view.as_pointer()),
                ('c' as i8),
                (18446744073709551615 as usize),
            )
        }) == 4_usize)
    );
}
pub fn compare_46() {
    object!(
        a,
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            Ptr::<i8>::from_string_literal(b"abc")
        )
    );
    object!(
        b,
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            Ptr::<i8>::from_string_literal(b"abd")
        )
    );
    assert!(
        (({ operator_lt_3({ (*a.borrow()).clone() }, { (*b.borrow()).clone() },) })
            && ({ operator_ne_22({ (*a.borrow()).clone() }, { (*b.borrow()).clone() },) })
            && ({ operator_ge_26({ (*b.borrow()).clone() }, { (*a.borrow()).clone() },) })
            && (({
                std_basic_string_view_char__std_char_traits_char__::compare_28(
                    LvalueRef::bind(a.as_pointer()),
                    { (*b.borrow()).clone() },
                )
            }) < 0))
    );
    assert!(
        ((({
            std_basic_string_view_char__std_char_traits_char__::compare_30(
                LvalueRef::bind(a.as_pointer()),
                0_usize,
                2_usize,
                { (*b.borrow()).clone() },
                0_usize,
                2_usize,
            )
        }) == 0)
            && ({
                operator_eq_21(
                    {
                        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_basic_string_view_char__std_char_traits_char__::constructor_4(
                            __v.as_pointer(),
                            Ptr::<i8>::from_string_literal(b"abc"),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    { (*a.borrow()).clone() },
                )
            })
            && ({
                operator_lt_24({ (*a.borrow()).clone() }, {
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"b"),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            }))
    );
    assert!(
        (({
            operator_lt_3(
                ({ operator_literal_sv_28(Ptr::<i8>::from_string_literal(b"ab"), 2_usize) }),
                { (*a.borrow()).clone() },
            )
        }) && ({
            operator_gt_25(
                ({ operator_literal_sv_28(Ptr::<i8>::from_string_literal(b"\xff"), 1_usize) }),
                { (*a.borrow()).clone() },
            )
        }))
    );
}
pub fn strings_47() {
    object!(text, (Vec<i8>), |text| {
        temporary!(__tmp_21: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_21 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_48(
                text.clone(),
                LvalueRef::bind(kName_40.with(|v| v.as_pointer())),
                LvalueRef::bind(__tmp_21.as_pointer()),
            )
        })
    });
    {
        temporary!(__tmp_22: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_22 = Rc::new(RefCell::new(
                    ({ operator_literal_sv_28(Ptr::<i8>::from_string_literal(b" "), 1_usize,) })
                ))
            );
            basic_string_operator_PlusEqual_49(
                LvalueRef::bind(text.as_pointer()),
                LvalueRef::bind(__tmp_22.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_23: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_23 = Rc::new(RefCell::new(
                    ({ operator_literal_sv_28(Ptr::<i8>::from_string_literal(b"a "), 2_usize,) })
                ))
            );
            basic_string_insert_50(
                LvalueRef::bind(
                    ({
                        temporary!(
                            __tmp_24 = Rc::new(RefCell::new(
                                ({
                                    operator_literal_sv_28(
                                        Ptr::<i8>::from_string_literal(b"view"),
                                        4_usize,
                                    )
                                })
                            ))
                        );
                        basic_string_append_51(
                            LvalueRef::bind(text.as_pointer()),
                            LvalueRef::bind(__tmp_24.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ),
                0_usize,
                LvalueRef::bind(__tmp_23.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_25: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((Ptr::<i8>::from_string_literal(b"a constant view")).with_c_str(|__s| (*text
                .borrow())[..(*text.borrow()).len().saturating_sub(1)]
                == *__s))
                && ((({
                    temporary!(
                        __tmp_25 = Rc::new(RefCell::new(
                            ({
                                operator_literal_sv_28(
                                    Ptr::<i8>::from_string_literal(b"view"),
                                    4_usize,
                                )
                            })
                        ))
                    );
                    basic_string_find_52(
                        LvalueRef::bind(text.as_pointer()),
                        LvalueRef::bind(__tmp_25.as_pointer()),
                        0_usize,
                    )
                }) as u64)
                    == 11_u64))
        )
    };
    assert!(
        ((({
            basic_string_compare_53(
                LvalueRef::bind(text.as_pointer()),
                LvalueRef::bind(kName_40.with(|v| v.as_pointer())),
            )
        }) < 0)
            && ({
                operator_ne_23(
                    ({ basic_string_convert_43(LvalueRef::bind(text.as_pointer())) }),
                    { (*kName_40.with(Value::clone).borrow()).clone() },
                )
            }))
    );
    let back: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(
        ({ basic_string_convert_43(LvalueRef::bind(text.as_pointer())) }),
    ));
    {
        temporary!(__tmp_27: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*text.borrow_mut()) = (temporary!(
                __tmp_26,
                ({
                    temporary!(
                        __tmp_27 = Rc::new(RefCell::new(
                            ({
                                std_basic_string_view_char__std_char_traits_char__::substr(
                                    LvalueRef::bind(back.as_pointer()),
                                    2_usize,
                                    8_usize,
                                )
                            })
                        ))
                    );
                    temporary!(__tmp_28 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                    basic_string_construct_48(
                        __tmp_26.as_pointer(),
                        LvalueRef::bind(__tmp_27.as_pointer()),
                        LvalueRef::bind(__tmp_28.as_pointer()),
                    )
                })
            ))
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars());
        }
    };
    assert!(
        ({
            operator_eq_21(
                ({ basic_string_convert_43(LvalueRef::bind(text.as_pointer())) }),
                { (*kName_40.with(Value::clone).borrow()).clone() },
            )
        })
    );
    match (({
        operator_shl_27(
            LvalueRef::bind(
                match (({
                    operator_shl_27(LvalueRef::bind(libcc2rs::cout()), {
                        (*kName_40.with(Value::clone).borrow()).clone()
                    })
                })
                .as_pointer(),)
                {
                    (__tmp_30,) => {
                        __tmp_30.with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                        (__tmp_30).clone()
                    }
                },
            ),
            ({ operator_literal_sv_28(Ptr::<i8>::from_string_literal(b"view"), 4_usize) }),
        )
    })
    .as_pointer(),)
    {
        (__tmp_29,) => {
            __tmp_29.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
}
pub fn keys_54() {
    object!(sorted, (std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ ), |sorted| { temporary!(__tmp_32: Value<Box<[ (Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_31: Value<CxxInitializerList<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_11(sorted.clone(), ParameterObject::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_32 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new(({ let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"x" ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((1 )))) , (Rc::new(RefCell::new(({ let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"a" ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((2 )))) , ] ) ))).decay() ), 2) )))) )  });
    {
        temporary!(__tmp_33: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( { operator_eq_20 ( { ((*(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::begin_18 ( LvalueRef::bind(field_ptr!(sorted .as_pointer() , __base) ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).0.borrow()) ).clone()  } , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"a" ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ) && ( ( ((( { temporary!(__tmp_34, std_basic_string_view_char__std_char_traits_char__::constructor_4(__tmp_34.as_pointer(), Ptr::<i8 >::from_string_literal(b"x" ) ) ); std_map_std_basic_string_view_char__std_char_traits_char____int__std_less_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ :: operator_index_4 ( LvalueRef::bind(sorted .as_pointer() ) , RvalueRef ::bind ( __tmp_34.as_pointer() ) , ) } ) ).as_pointer().read()) == 1 ) ) ))
    };
    object!(hashed, std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___::constructor_1());
    {
        temporary!(__tmp_35: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_35, std_basic_string_view_char__std_char_traits_char__::constructor_4(__tmp_35.as_pointer(), Ptr::<i8 >::from_string_literal(b"k" ) ) ); std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ :: operator_index_3 ( LvalueRef::bind(hashed .as_pointer() ) , RvalueRef ::bind ( __tmp_35.as_pointer() ) , ) } ) ).as_pointer() .write( 4 )
    };
    {
        temporary!(__tmp_36: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ((( { temporary!(__tmp_36, std_basic_string_view_char__std_char_traits_char__::constructor_4(__tmp_36.as_pointer(), Ptr::<i8 >::from_string_literal(b"k" ) ) ); std_unordered_map_std_basic_string_view_char__std_char_traits_char____int__std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___ :: operator_index_3 ( LvalueRef::bind(hashed .as_pointer() ) , RvalueRef ::bind ( __tmp_36.as_pointer() ) , ) } ) ).as_pointer().read()) == 4 ) ) && ( ( ( { temporary!(__tmp_37, std_basic_string_view_char__std_char_traits_char__::constructor_4(__tmp_37.as_pointer(), Ptr::<i8 >::from_string_literal(b"z" ) ) ); std___cpp2rust_hash_table_std_basic_string_view_char__std_char_traits_char____std_pair_const_std_basic_string_view_char__std_char_traits_char____int___std___cpp2rust_key_of_map_std_basic_string_view_char__std_char_traits_char____int___std_hash_std_basic_string_view_char__std_char_traits_char_____std_equal_to_std_basic_string_view_char__std_char_traits_char_____std_allocator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int____true_::count ( LvalueRef::bind(field_ptr!(hashed .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_37.as_pointer() ) , ) } ) == 0_usize ) ) ))
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ views_42() });
    ({ search_45() });
    ({ compare_46() });
    ({ strings_47() });
    ({ keys_54() });
    return 0;
}
pub fn basic_string_construct_44(
    __return: Ptr<Vec<i8>>,
    first: std_reverse_iterator_const_char_ptr_,
    last: std_reverse_iterator_const_char_ptr_,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let first: Value<std_reverse_iterator_const_char_ptr_> = Rc::new(RefCell::new(first));
    let last: Value<std_reverse_iterator_const_char_ptr_> = Rc::new(RefCell::new(last));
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
                let mut __tmp_38 = {
                    (({
                        std_reverse_iterator_const_char_ptr_::operator_deref(LvalueRef::bind(
                            first.as_pointer(),
                        ))
                    })
                    .const_cast()
                    .read())
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_38));
                    (*__b0).push(0)
                })
            };
        }
        std_reverse_iterator_const_char_ptr_::operator_inc_8(LvalueRef::bind(first.as_pointer()));
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_convert_43(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.const_cast();
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            (self_.decay()),
            { ((*self_.upgrade().deref()).len() - 1) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn basic_string_construct_48(
    __return: Ptr<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let view = view.const_cast();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_39 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            })
        };
        let mut __tmp_40 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            })
        };
        let mut __v = Vec::with_capacity((__tmp_40) + 1);
        (__tmp_39).with_slice((__tmp_40), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_operator_PlusEqual_49(
    self_: LvalueRef<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        let mut __tmp_41 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            })
        };
        let mut __tmp_42 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            })
        };
        let __s = (__tmp_41).with_slice((__tmp_42), |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn basic_string_append_51(
    self_: LvalueRef<Vec<i8>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        let mut __tmp_43 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                    (view).clone(),
                ))
            })
        };
        let mut __tmp_44 = {
            ({
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    (view).clone(),
                ))
            })
        };
        let __s = (__tmp_43).with_slice((__tmp_44), |__s| __s.to_vec());
        self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        (self_).clone()
    });
}
pub fn basic_string_insert_50(
    self_: LvalueRef<Vec<i8>>,
    mut pos: usize,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    let view = view.const_cast();
    return LvalueRef::bind({
        temporary!(__tmp_46: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_45 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        temporary!(__tmp_46 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_48(
                            __v.as_pointer(),
                            LvalueRef::bind((view).clone()),
                            LvalueRef::bind(__tmp_46.as_pointer()),
                        )
                    });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars((pos), (__tmp_45).chars()));
            (self_).clone()
        }
    });
}
pub fn basic_string_find_52(
    self_: LvalueRef<Const<Vec<i8>>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    mut pos: usize,
) -> usize {
    let self_ = self_.const_cast();
    let view = view.const_cast();
    return {
        temporary!(__tmp_47: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_basic_string_view_char__std_char_traits_char__::find_43(
                LvalueRef::bind(temporary!(
                    __tmp_47 = Rc::new(RefCell::new(
                        ({ basic_string_convert_43(LvalueRef::bind((self_).clone()),) })
                    ))
                )),
                view.read(),
                pos,
            )
        })
    };
}
pub fn basic_string_compare_53(
    self_: LvalueRef<Const<Vec<i8>>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> i32 {
    let self_ = self_.const_cast();
    let view = view.const_cast();
    return {
        temporary!(__tmp_48: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_basic_string_view_char__std_char_traits_char__::compare_28(
                LvalueRef::bind(temporary!(
                    __tmp_48 = Rc::new(RefCell::new(
                        ({ basic_string_convert_43(LvalueRef::bind((self_).clone()),) })
                    ))
                )),
                view.read(),
            )
        })
    };
}
pub fn char_traits_eq_19(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_lt_18(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (((a.read()) as u8) as i32) } < { (((b.read()) as u8) as i32) });
    }
    panic!("ub: non-void function does not return a value")
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type IndirectionResult = LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type IndirectionResult = LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<std_basic_string_view_char__std_char_traits_char__>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_basic_string_view_char__std_char_traits_char__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for std_basic_string_view_char__std_char_traits_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_hash_std_basic_string_view_char__std_char_traits_char___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_view_char__std_char_traits_char___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_basic_string_view_char__std_char_traits_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_view_char__std_char_traits_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = npos_17.with(|_| ());
    let _ = kName_40.with(|_| ());
}
