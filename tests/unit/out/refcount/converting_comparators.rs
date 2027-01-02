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
pub struct std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<Vec<i8>>>,
}
impl std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<Vec<i8>> >, ) { let container = container.as_pointer(); field!(this, container_).write((  container   ).clone() ); } pub fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); let value = value.as_pointer(); CxxVector::push_back((field!(this , container_).cloned() ).bind_lvalue(), ((value ).clone()).bind_rvalue()) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { type DifferenceType = () ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }pub fn back_inserter_0 ( container: LvalueRef<CxxVector<Vec<i8>> >, ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::constructor_1(__v.as_pointer(), LvalueRef::bind((container ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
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
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__
{
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_void_ {}
impl std_less_void_ {
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (*a.upgrade().deref())
            .compare_chars((*b.upgrade().deref()).chars())
            .is_lt();
    }
    pub fn operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return {
            operator_lt_1({ (*a.upgrade().deref()).clone() }, {
                basic_string_convert_2(LvalueRef::bind((b).clone()))
            })
        };
    }
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return {
            operator_lt_3({ basic_string_convert_2(LvalueRef::bind((a).clone())) }, {
                (*b.upgrade().deref()).clone()
            })
        };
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
impl std_function_unsigned_long__const_char_ptr__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>>,
    ) {
        let f = f.as_pointer();
        field!(this, callable_).write(  { std_function_unsigned_long__const_char_ptr__::make_17_class__lambda_at_converting_comparators_cpp_61_43_ ( RvalueRef ::bind ( (f ).clone() ) , ) }   );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_unsigned_long__const_char_ptr__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>,
}
impl std_function_unsigned_long__const_char_ptr__ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: Ptr<i8>) -> u64 {
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            std::process::abort();
        }
        return {
            std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                (args).clone(),
            )
        };
    }
    fn make_17_class__lambda_at_converting_comparators_cpp_61_43_(
        f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>>,
    ) -> Ptr<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_unsigned_long__const_char_ptr__ {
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
impl std_function_bool__std_basic_string_char___std_basic_string_char___ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<Less_4>) {
        let f = f.as_pointer();
        field!(this, callable_).write(  { std_function_bool__std_basic_string_char___std_basic_string_char___::make_17_struct_Less ( RvalueRef ::bind ( (f ).clone() ) , ) }   );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_bool__std_basic_string_char___std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    callable_:
        Ptr<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>,
}
impl std_function_bool__std_basic_string_char___std_basic_string_char___ {
    pub fn constructor_3(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_function_bool__std_basic_string_char___std_basic_string_char___>,
        >,
    ) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<
            std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
        >::null());
        if !((field!(other, callable_).cloned()).is_null()) {
            let __rhs = {
                std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::clone_virtual ( LvalueRef::bind(field!(other, callable_).cloned() ) , )
            };
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_function_bool__std_basic_string_char___std_basic_string_char___>,
    ) {
        let other = other.as_pointer();
        field!(this, callable_).write(field!(other, callable_).cloned());
        field!(other, callable_).write(Ptr::<
            std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
        >::null());
    }
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        args_0: ParameterObject<Vec<i8>>,
        args_1: ParameterObject<Vec<i8>>,
    ) -> bool {
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            std::process::abort();
        }
        return {
            std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::call_virtual ( LvalueRef::bind(field!(this , callable_).cloned() ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , )
        };
    }
    fn make_17_struct_Less(
        f: RvalueRef<Less_4>,
    ) -> Ptr<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>
    {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_bool__std_basic_string_char___std_basic_string_char___ {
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
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable>,
}
pub struct std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>),
    pub call:
        fn(LvalueRef<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>, Ptr<i8>) -> u64,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>>,
    ) -> Ptr<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    const __VTABLE_0: std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable =
        std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>(
                c"St24__cpp2rust_callable_baseImJPKcEE",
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
        this: LvalueRef<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>,
        __a0: Ptr<i8>,
    ) -> u64 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>>,
    ) -> Ptr<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>,
    ) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_unsigned_long__const_char_ptr_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::__VTABLE_0,
        ));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable,
    >,
}
pub struct std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable
{
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete:
        fn(Ptr<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>),
    pub __destroy:
        fn(Ptr<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>),
    pub call: fn(
        LvalueRef<
            std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
        >,
        RvalueRef<Vec<i8>>,
        RvalueRef<Vec<i8>>,
    ) -> bool,
    pub clone: fn(
        LvalueRef<
            Const<
                std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) -> Ptr<
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
    >,
    pub type_: fn(
        LvalueRef<
            Const<
                std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ {
    const __VTABLE_0: std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable = std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>(c"St24__cpp2rust_callable_baseIbJNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES5_EE"),__cast: |__this, __type|  { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); } None },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,__a1,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),};
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
        >,
        __a0: RvalueRef<Vec<i8>>,
        __a1: RvalueRef<Vec<i8>>,
    ) -> bool {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0, __a1)
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>
    {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
        >,
    ) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
    }
}
impl Destructible
    for std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_unsigned_long__const_char_ptr_,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn(LvalueRef<Const<Vec<i8>>>) -> usize>,
}
impl std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ { const __VTABLE_0: std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable = std___cpp2rust_callable_base_unsigned_long__const_char_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>(c"St19__cpp2rust_callableIZ4mainE3$_0mJPKcEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>(offset_of_field!(std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>, __a0: Ptr< i8 > ,)  -> u64 { std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>>, )  -> Ptr< std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ > { std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,) -> usize > >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,) -> usize > >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , mut args : Ptr< i8 > , ) -> u64 { let this = this.as_pointer(); { return   { temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new({let mut __bytes = (args ).to_c_bytes(); __bytes.push(0); __bytes} ))); ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) }   } as u64   ;
} panic!("ub: non-void function does not return a value") } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_unsigned_long__const_char_ptr_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = this.const_cast(); return LvalueRef ::bind ( (  { type_info_of_5 ( Ptr::<i8 >::from_string_literal(b"Z4mainE3$_0" ) , ) }   ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_unsigned_long__const_char_ptr_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_converting_comparators_cpp_61_43___unsigned_long__const_char_ptr_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__,
    #[offset(8)]
    #[byte_size(1)]
    f_: Less_4,
}
impl std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ {
    const __VTABLE_0: std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable = std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char___VTable {__type: TypeInfo::of::<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__>(c"St19__cpp2rust_callableIZ4mainE4LessbJNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEES6_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__>(offset_of_field!(std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__>() { return Some(Box::new(__p.clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__>(offset_of_field!(std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__>(offset_of_field!(std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,|  { std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__>(offset_of_field!(std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base))), __a0,__a1,) },clone: |__this, |  { std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__>(offset_of_field!(std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base))), ) },type_: |__this, |  { std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__>(offset_of_field!(std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
        >,
        __a0: RvalueRef<Vec<i8>>,
        __a1: RvalueRef<Vec<i8>>,
    ) -> bool {
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,__a1,)
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>
    {
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), )
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<
                std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), )
    }
}
impl std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<Less_4>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::constructor_1(field_ptr!(this, __base)) ;
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<Less_4>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::constructor_1(field_ptr!(this, __base)) ;
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
        field!(this, f_).write(*f.upgrade().deref());
    }
    pub fn call(
        this: LvalueRef<Self>,
        args_0: RvalueRef<Vec<i8>>,
        args_1: RvalueRef<Vec<i8>>,
    ) -> bool {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        {
            return {
                Less_4::operator_call(
                    LvalueRef::bind(field_ptr!(this, f_)),
                    LvalueRef::bind((args_0).clone()),
                    LvalueRef::bind((args_1).clone()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(
        this: LvalueRef<Const<Self>>,
    ) -> Ptr<std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__>
    {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_5(Ptr::<i8>::from_string_literal(b"Z4mainE4Less")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
        field!(this, f_).write(field!(_a0, f_).read());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_bool__std_basic_string_char___std_basic_string_char__::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable_Less__bool__std_basic_string_char___std_basic_string_char__::__VTABLE_0));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_ });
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
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>,
) -> Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_copied_9(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_10(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_11(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_12(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_13(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char___int_ {}
impl std___cpp2rust_key_of_map_std_basic_string_char___int_ {
    pub fn key(value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_8 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int____std_pair_const_std_basic_string_char___int___std_allocator_std_pair_const_std_basic_string_char___int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(
            field_ptr!(this, value),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(field_ptr!(this, value), ((args).clone()).bind_rvalue());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        move_keyed_pair(
            field_ptr!(this, value),
            (field_ptr!(_a0, value)).bind_rvalue(),
        );
    }
}
pub fn __cpp2rust_tree_next_15(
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
pub fn __cpp2rust_tree_previous_16(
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
pub fn __cpp2rust_tree_replace_17(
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
pub fn __cpp2rust_tree_rotate_left_18(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_17((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_19(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_17((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_20(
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
                    __cpp2rust_tree_rotate_left_18((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_19((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_19((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_18((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) ;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>
    {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_15(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
        let this = this.as_pointer();
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ = (  * this .upgrade().deref()   ).clone() ;
        let __rhs = { __cpp2rust_tree_next_15(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
        >,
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_ne_21(
    a: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
    b: LvalueRef<
        Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_void_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_void_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_43_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_9 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_1: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_1,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_1.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_2: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_2 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_ne_21 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_2.as_pointer() ) , ) }   } { 'for_body: { { temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_16 ( (parent ).clone() , ) }   ;
} return if   { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_20 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char___int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ { let this = this.as_pointer(); { return { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_4,   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_struct_std_pair_const_class_std_basic_string_char___int__ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<i32>) > , mut last : Ptr< (Value<Vec<i8>>, Value<i32>) > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { { { temporary!(__tmp_5: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::insert_40 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (first ).clone() ) , ) }   } ;
} first . prefix_inc () ;
} } pub fn count_68_class_std_basic_string_view_char__struct_std_less_void__struct_std___is_transparent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__count_84_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
} fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __lower_bound_81_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __upper_bound_82_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if   { std_less_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __count_84_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut last : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__upper_bound_82_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
let mut count : usize = 0_usize ;
;
;
{ let mut link : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__lower_bound_81_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
'loop_: while  { (link ).clone() } != { (last ).clone() }  { 'for_body: { count . prefix_inc () ;
} link =   { __cpp2rust_tree_next_15 ( (link ).clone() , ) }   ;
} } return count ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___int__std_less_void___value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_void_,
}
impl std_map_std_basic_string_char___int__std_less_void___value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_ , }
impl std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} }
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
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn compare_28(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_23(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_23(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_6: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_6 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_24(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
pub fn operator_eq_25(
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
pub fn operator_lt_26(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    return ({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            b,
        )
    }) < 0;
}
pub fn operator_lt_1(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    return ({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            b,
        )
    }) < 0;
}
pub fn operator_lt_3(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    return ({
        std_basic_string_view_char__std_char_traits_char__::compare_28(
            LvalueRef::bind(a.as_pointer()),
            b,
        )
    }) < 0;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Meters {
    #[offset(0)]
    pub v: f64,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Feet {
    #[offset(0)]
    pub v: f64,
}
impl Feet {
    pub fn to_Meters(this: LvalueRef<Const<Self>>) -> Meters {
        let this = this.const_cast();
        return Meters {
            v: (field!(this, v).read() * 0.3_f64),
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Key {
    #[offset(0)]
    pub k: i32,
}
impl Key {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, k).write(i);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, CxxVector<Vec<i8>>, |s| {
        temporary!(__tmp_7: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            s.clone(),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_7 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"aa")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new((*s.borrow()).begin())));
            temporary!(__tmp_9 = Rc::new(RefCell::new((*s.borrow()).end())));
            sort_27(
                ParameterObject::bind(__tmp_8.as_pointer()),
                ParameterObject::bind(__tmp_9.as_pointer()),
                FnPtr::<
                    fn(
                        std_basic_string_view_char__std_char_traits_char__,
                        std_basic_string_view_char__std_char_traits_char__,
                    ) -> bool,
                >::new(
                    |a: std_basic_string_view_char__std_char_traits_char__,
                     b: std_basic_string_view_char__std_char_traits_char__|
                     -> bool {
                        {
                            let a: Value<std_basic_string_view_char__std_char_traits_char__> =
                                Rc::new(RefCell::new(a));
                            let b: Value<std_basic_string_view_char__std_char_traits_char__> =
                                Rc::new(RefCell::new(b));
                            return (({
                                std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(a.as_pointer()),
                                )
                            }) > ({
                                std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(b.as_pointer()),
                                )
                            })) || ((({
                                std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(a.as_pointer()),
                                )
                            }) == ({
                                std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind(b.as_pointer()),
                                )
                            })) && ({
                                operator_lt_26({ (*a.borrow()).clone() }, { (*b.borrow()).clone() })
                            }));
                        }
                    },
                ),
            )
        }
    };
    printf!(
        b"%s %s\n",
        ({ (*s.borrow()).element(0_usize) }).decay(),
        ({ (*s.borrow()).element(1_usize) }).decay()
    );
    object!(mut c, CxxVector<Ptr<i8>>, |c| CxxVector::construct(
        c,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                Ptr::<i8>::from_string_literal(b"b"),
                Ptr::<i8>::from_string_literal(b"aa"),
                Ptr::<i8>::from_string_literal(b"c"),
            ]))))
            .decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_10 = Rc::new(RefCell::new((c).begin())));
            temporary!(__tmp_11 = Rc::new(RefCell::new((c).end())));
            sort_28(
                ParameterObject::bind(__tmp_10.as_pointer()),
                ParameterObject::bind(__tmp_11.as_pointer()),
                {
                    FnPtr::<fn(LvalueRef<Const<Vec<i8>>>, LvalueRef<Const<Vec<i8>>>) -> bool>::new(
                        |a: LvalueRef<Const<Vec<i8>>>, b: LvalueRef<Const<Vec<i8>>>| -> bool {
                            {
                                let a = a.const_cast();
                                let b = b.const_cast();
                                return (*a.upgrade().deref())
                                    .compare_chars((*b.upgrade().deref()).chars())
                                    .is_lt();
                            }
                        },
                    )
                },
            )
        }
    };
    printf!(
        b"%s %s\n",
        (c).element(0_usize).read(),
        (c).element(1_usize).read()
    );
    object!(mut f, CxxVector<Feet>, |f| CxxVector::construct(
        f,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                Feet { v: 3_f64 },
                Feet { v: 1_f64 },
                Feet { v: 2_f64 },
            ]))))
            .decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_12 = Rc::new(RefCell::new((f).begin())));
            temporary!(__tmp_13 = Rc::new(RefCell::new((f).end())));
            stable_sort_generic_29(
                ParameterObject::bind(__tmp_12.as_pointer()),
                ParameterObject::bind(__tmp_13.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<Meters>>, LvalueRef<Const<Meters>>) -> bool>::new(
                    |a: LvalueRef<Const<Meters>>, b: LvalueRef<Const<Meters>>| -> bool {
                        {
                            let a = a.const_cast();
                            let b = b.const_cast();
                            return { field!(a, v).read() } < { field!(b, v).read() };
                        }
                    },
                ),
            )
        }
    };
    printf!(
        b"%g %g\n",
        field!((f).element(0_usize), v).read(),
        field!((f).element(1_usize), v).read()
    );
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_14 = Rc::new(RefCell::new((f).begin())));
            temporary!(__tmp_15 = Rc::new(RefCell::new((f).end())));
            sort_30(
                ParameterObject::bind(__tmp_14.as_pointer()),
                ParameterObject::bind(__tmp_15.as_pointer()),
                FnPtr::<fn(Meters, Meters) -> bool>::new(|mut a: Meters, mut b: Meters| -> bool {
                    {
                        return a.v > b.v;
                    }
                }),
            )
        }
    };
    printf!(
        b"%g %g\n",
        field!((f).element(0_usize), v).read(),
        field!((f).element(1_usize), v).read()
    );
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([3, 1, 2,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_16 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_17 = Rc::new(RefCell::new((v).end())));
            sort_31(
                ParameterObject::bind(__tmp_16.as_pointer()),
                ParameterObject::bind(__tmp_17.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>::new(
                    |a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>| -> bool {
                        {
                            let a = a.const_cast();
                            let b = b.const_cast();
                            return { field!(a, k).read() } < { field!(b, k).read() };
                        }
                    },
                ),
            )
        }
    };
    printf!(
        b"%d %d\n",
        (v).element(0_usize).read(),
        (v).element(1_usize).read()
    );
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(__tmp_18 = Rc::new(RefCell::new((c).begin())));
                temporary!(__tmp_19 = Rc::new(RefCell::new((c).end())));
                count_if_32(
                    ParameterObject::bind(__tmp_18.as_pointer()),
                    ParameterObject::bind(__tmp_19.as_pointer()),
                    FnPtr::<fn(std_basic_string_view_char__std_char_traits_char__) -> bool>::new(
                        |x: std_basic_string_view_char__std_char_traits_char__| -> bool {
                            {
                                let x: Value<std_basic_string_view_char__std_char_traits_char__> =
                                    Rc::new(RefCell::new(x));
                                return ({
                                    std_basic_string_view_char__std_char_traits_char__::size(
                                        LvalueRef::bind(x.as_pointer()),
                                    )
                                }) == 1_usize;
                            }
                        },
                    ),
                )
            }) as i32
        )
    };
    {
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (match (
                temporary!(__tmp_21, {
                    temporary!(__tmp_22 = Rc::new(RefCell::new((v).begin())));
                    temporary!(__tmp_23 = Rc::new(RefCell::new((v).end())));
                    find_if_33(
                        __tmp_21.as_pointer(),
                        ParameterObject::bind(__tmp_22.as_pointer()),
                        ParameterObject::bind(__tmp_23.as_pointer()),
                        FnPtr::<fn(Key) -> bool>::new(|mut x: Key| -> bool {
                            {
                                return x.k == 2;
                            }
                        }),
                    )
                }),
                temporary!(__tmp_25 = Rc::new(RefCell::new((v).begin()))),
            ) {
                (__tmp_20, __tmp_24) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_20).clone()).bind_lvalue_const(),
                            ((__tmp_24).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    {
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            temporary!(__tmp_26 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_27 = Rc::new(RefCell::new((v).end())));
            accumulate_34(
                ParameterObject::bind(__tmp_26.as_pointer()),
                ParameterObject::bind(__tmp_27.as_pointer()),
                0,
                FnPtr::<fn(i64, LvalueRef<Const<Key>>) -> i32>::new(
                    |mut a: i64, b: LvalueRef<Const<Key>>| -> i32 {
                        {
                            let b = b.const_cast();
                            return { a as i32 } + { field!(b, k).read() };
                        }
                    },
                ),
            )
        })
    };
    object!(t, CxxVector<Vec<i8>>, |t| CxxVector::construct(
        t.clone(),
        ()
    ));
    {
        temporary!(__tmp_28: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_28 = Rc::new(RefCell::new((c).begin())));
            temporary!(__tmp_29 = Rc::new(RefCell::new((c).end())));
            transform_35(
                ParameterObject::bind(__tmp_28.as_pointer()),
                ParameterObject::bind(__tmp_29.as_pointer()),
                { back_inserter_0(LvalueRef::bind(t.as_pointer())) },
                FnPtr::<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>)>::new(
                    |__return: Ptr<Vec<i8>>, x: ParameterObject<Vec<i8>>| {
                        let x = x.as_pointer();
                        __return.write({
                            let mut r = { (*x.upgrade().deref()).clone() };
                            r.pop();
                            (Ptr::<i8>::from_string_literal(b"!"))
                                .with_c_str(|__s| r.extend_from_slice(__s));
                            r.push(0);
                            r
                        });
                        return;
                    },
                ),
            )
        }
    };
    printf!(b"%s\n", ({ (*t.borrow()).element(0_usize) }).decay());
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_30 = Rc::new(RefCell::new((c).begin())));
            temporary!(__tmp_31 = Rc::new(RefCell::new((c).end())));
            for_each_36(
                ParameterObject::bind(__tmp_30.as_pointer()),
                ParameterObject::bind(__tmp_31.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<Vec<i8>>>)>::new(|x: LvalueRef<Const<Vec<i8>>>| {
                    let x = x.const_cast();
                    printf!(b"%s ", x.decay());
                }),
            )
        }
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    object!(g, std_function_unsigned_long__const_char_ptr__, |g| {
        temporary!(__tmp_32: Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,) -> usize > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_function_unsigned_long__const_char_ptr__::constructor_5_1(
            g.clone(),
            RvalueRef::bind(temporary!(
                __tmp_32 = Rc::new(RefCell::new(
                    FnPtr::<fn(LvalueRef<Const<Vec<i8>>>) -> usize>::new(
                        |x: LvalueRef<Const<Vec<i8>>>| -> usize {
                            {
                                let x = x.const_cast();
                                return (*x.upgrade().deref()).len() - 1;
                            }
                        }
                    )
                ))
            )),
        )
    });
    printf!(b"%zu\n", {
        std_function_unsigned_long__const_char_ptr__::operator_call(
            LvalueRef::bind(g.as_pointer()),
            Ptr::<i8>::from_string_literal(b"four"),
        )
    });
    object!(lb, RandomAccessIterator<i32>, |lb| {
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_33 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_34 = Rc::new(RefCell::new((v).end())));
            temporary!(__tmp_35 = Rc::new(RefCell::new(2)));
            lower_bound_37(
                lb.clone(),
                ParameterObject::bind(__tmp_33.as_pointer()),
                ParameterObject::bind(__tmp_34.as_pointer()),
                LvalueRef::bind(__tmp_35.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>::new(
                    |a: LvalueRef<Const<Key>>, b: LvalueRef<Const<Key>>| -> bool {
                        {
                            let a = a.const_cast();
                            let b = b.const_cast();
                            return { field!(a, k).read() } < { field!(b, k).read() };
                        }
                    },
                ),
            )
        }
    });
    {
        temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (match (temporary!(__tmp_37 = Rc::new(RefCell::new((v).begin()))),) {
                (__tmp_36,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (lb.as_pointer()).bind_lvalue_const(),
                            ((__tmp_36).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    {
        temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_38 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_39 = Rc::new(RefCell::new((v).end())));
            temporary!(__tmp_40 = Rc::new(RefCell::new((f).begin())));
            equal_38(
                ParameterObject::bind(__tmp_38.as_pointer()),
                ParameterObject::bind(__tmp_39.as_pointer()),
                ParameterObject::bind(__tmp_40.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<Key>>, Meters) -> bool>::new(
                    |a: LvalueRef<Const<Key>>, mut b: Meters| -> bool {
                        {
                            let a = a.const_cast();
                            printf!(b"%d %g\n", field!(a, k).read(), b.v);
                            return true;
                        }
                    },
                ),
            )
        }
    };
    {
        temporary!(__tmp_43: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range((s .as_pointer() ).bind_lvalue(), (temporary!(__tmp_41, Constructor::construct( __tmp_41.as_pointer() , ((temporary!(__tmp_42,   { temporary!(__tmp_43 = Rc::new(RefCell::new(( *s.borrow()  ).begin() ))); temporary!(__tmp_44 = Rc::new(RefCell::new(( *s.borrow()  ).end() ))); remove_if_39 ( __tmp_42.as_pointer() , ParameterObject::bind(__tmp_43.as_pointer()) , ParameterObject::bind(__tmp_44.as_pointer()) , FnPtr::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> bool >::new ( | mut x : std_basic_string_view_char__std_char_traits_char__ , | -> bool { { return   { operator_eq_25 ( x , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"b" ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   ;
} } ) , ) }   )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_45, Constructor::construct( __tmp_45.as_pointer() , ((({ Rc::new(RefCell::new(( *s.borrow()  ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    printf!(b"%zu\n", (*s.borrow()).size());
    {
        temporary!(__tmp_47: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s\n",
            {
                let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
                Subscripting::subscripting(
                    (temporary!(__tmp_46, {
                        temporary!(__tmp_47 = Rc::new(RefCell::new((c).begin())));
                        temporary!(__tmp_48 = Rc::new(RefCell::new((c).end())));
                        min_element_40(
                            __tmp_46.as_pointer(),
                            ParameterObject::bind(__tmp_47.as_pointer()),
                            ParameterObject::bind(__tmp_48.as_pointer()),
                            {
                                FnPtr::<
                                    fn(ParameterObject<Vec<i8>>, ParameterObject<Vec<i8>>) -> bool,
                                >::new(
                                    |a: ParameterObject<Vec<i8>>,
                                     b: ParameterObject<Vec<i8>>|
                                     -> bool {
                                        {
                                            let a = a.as_pointer();
                                            let b = b.as_pointer();
                                            return (*a.upgrade().deref())
                                                .compare_chars((*b.upgrade().deref()).chars())
                                                .is_lt();
                                        }
                                    },
                                )
                            },
                        )
                    }))
                    .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read()
        )
    };
    {
        temporary!(__tmp_49: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_49 = Rc::new(RefCell::new((c).begin())));
            temporary!(__tmp_50 = Rc::new(RefCell::new((c).end())));
            sort_41(
                ParameterObject::bind(__tmp_49.as_pointer()),
                ParameterObject::bind(__tmp_50.as_pointer()),
                <Less_4>::default(),
            )
        }
    };
    let mut fp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    > = FnPtr::<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >::new(
        |mut a: std_basic_string_view_char__std_char_traits_char__,
         mut b: std_basic_string_view_char__std_char_traits_char__|
         -> bool {
            {
                return { operator_lt_26(a, b) };
            }
        },
    );
    {
        temporary!(__tmp_51: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_51 = Rc::new(RefCell::new((*s.borrow()).begin())));
            temporary!(__tmp_52 = Rc::new(RefCell::new((*s.borrow()).end())));
            sort_42(
                ParameterObject::bind(__tmp_51.as_pointer()),
                ParameterObject::bind(__tmp_52.as_pointer()),
                (fp).clone(),
            )
        }
    };
    object!(
        fn_,
        std_function_bool__std_basic_string_char___std_basic_string_char___,
        |fn_| {
            temporary!(__tmp_53: Value<Less_4 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_function_bool__std_basic_string_char___std_basic_string_char___::constructor_5_1(
                fn_.clone(),
                RvalueRef::bind(temporary!(
                    __tmp_53 = Rc::new(RefCell::new(<Less_4>::default()))
                )),
            )
        }
    );
    {
        temporary!(__tmp_54: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<std_function_bool__std_basic_string_char___std_basic_string_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_54 = Rc::new(RefCell::new((c).begin())));
            temporary!(__tmp_55 = Rc::new(RefCell::new((c).end())));
            temporary!(
                __tmp_56,
                std_function_bool__std_basic_string_char___std_basic_string_char___::constructor_3(
                    __tmp_56.as_pointer(),
                    LvalueRef::bind(fn_.as_pointer())
                )
            );
            sort_43(
                ParameterObject::bind(__tmp_54.as_pointer()),
                ParameterObject::bind(__tmp_55.as_pointer()),
                ParameterObject::bind(__tmp_56.as_pointer()),
            )
        }
    };
    printf!(
        b"%s %s\n",
        (c).element(0_usize).read(),
        ({ (*s.borrow()).element(0_usize) }).decay()
    );
    let raw_: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([2, 3, 1])));
    {
        sort_44(
            raw_.decay(),
            raw_.decay().offset((3) as isize),
            FnPtr::<fn(Key, Key) -> bool>::new(|mut a: Key, mut b: Key| -> bool {
                {
                    return a.k > b.k;
                }
            }),
        )
    };
    printf!(b"%d\n", (*raw_.borrow())[(0) as usize]);
    object!(m,  std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___  , |m| { temporary!(__tmp_58: Value<Box<[ (Value<Vec<i8>>, Value<i32>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_57: Value<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_basic_string_char___int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___int___::constructor_11(m.clone(), ParameterObject::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_58 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes}  )), Rc::new(RefCell::new( 1  ))) , ] ) ))).decay()  , 1) )))) )  });
    {
        temporary!(__tmp_59: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                let __object = field_ptr!(m.as_pointer(), __base);
                temporary!(
                    __tmp_59,
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __tmp_59.as_pointer(),
                        Ptr::<i8>::from_string_literal(b"k")
                    )
                );
                std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___int___std___cpp2rust_key_of_map_std_basic_string_char___int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___int____true_::count_68_class_std_basic_string_view_char__struct_std_less_void__struct_std___is_transparent ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_59.as_pointer() ) , )
            }) as i32
        )
    };
    printf!(b"%s\n", {
        max_45(
            Ptr::<i8>::from_string_literal(b"x"),
            Ptr::<i8>::from_string_literal(b"y"),
            {
                FnPtr::<fn(ParameterObject<Vec<i8>>, ParameterObject<Vec<i8>>) -> bool>::new(
                    |a: ParameterObject<Vec<i8>>, b: ParameterObject<Vec<i8>>| -> bool {
                        {
                            let a = a.as_pointer();
                            let b = b.as_pointer();
                            return (*a.upgrade().deref())
                                .compare_chars((*b.upgrade().deref()).chars())
                                .is_lt();
                        }
                    },
                )
            },
        )
    });
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Less_4 {}
impl Less_4 {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (*b.upgrade().deref())
            .compare_chars((*a.upgrade().deref()).chars())
            .is_lt();
    }
}
pub fn advance_by_46(
    it: LvalueRef<RandomAccessIterator<i32>>,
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
pub fn advance_47(it: LvalueRef<RandomAccessIterator<i32>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_46(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn distance_between_48(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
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
pub fn distance_49(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_60: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_60,
                Constructor::construct(
                    __tmp_60.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_61,
                Constructor::construct(
                    __tmp_61.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_48(
                ParameterObject::bind(__tmp_60.as_pointer()),
                ParameterObject::bind(__tmp_61.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn for_each_36(
    first: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    last: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    f: FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>,
) -> FnPtr<fn(LvalueRef<Const<Vec<i8>>>)> {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let f: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(f));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_62: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_62 = Rc::new(RefCell::new({
                            let mut __bytes =
                                ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                    .as_pointer()
                                    .read())
                                .to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    (*f.borrow()).call(LvalueRef::bind(__tmp_62.as_pointer()))
                }
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*f.borrow()).move_from();
}
pub fn find_if_33(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    pred: FnPtr<fn(Key) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(Key) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        (*pred.borrow()).call({
            let __v: Value<Key> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Key::constructor_1(
                __v.as_pointer(),
                (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn count_if_32(
    first: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    last: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    pred: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> bool>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> bool>> =
        Rc::new(RefCell::new(pred));
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                (*pred.borrow()).call({
                    let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_basic_string_view_char__std_char_traits_char__::constructor_4(
                        __v.as_pointer(),
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer()
                            .read(),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                })
            } {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn equal_38(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<Feet>>,
    pred: FnPtr<fn(LvalueRef<Const<Key>>, Meters) -> bool>,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<Key>>, Meters) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                temporary!(__tmp_63: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                !({
                    temporary!(
                        __tmp_63,
                        Key::constructor_1(
                            __tmp_63.as_pointer(),
                            (Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                                .as_pointer()
                                .read()
                        )
                    );
                    (*pred.borrow()).call(LvalueRef::bind(__tmp_63.as_pointer()), {
                        Feet::to_Meters(LvalueRef::bind(
                            (Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ))
                    })
                })
            } {
                return false;
            }
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return true;
}pub fn transform_35 ( first : ParameterObject<RandomAccessIterator<Ptr< i8 >> > , last : ParameterObject<RandomAccessIterator<Ptr< i8 >> > , out : std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ , op : FnPtr<fn(Ptr< Vec<i8> > ,ParameterObject<Vec<i8> >,)> , ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out : Value<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ >  = Rc::new(RefCell::new(out)) ;
    let op: Value<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>)>> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_65: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_64: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_64, {
                        temporary!(
                            __tmp_65 = Rc::new(RefCell::new({
                                let mut __bytes = ((Indirection::indirection(
                                    ((first).clone()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .read())
                                .to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        );
                        (*op.borrow()).call(
                            __tmp_64.as_pointer(),
                            ParameterObject::bind(__tmp_65.as_pointer()),
                        )
                    });
                    std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_assign_3 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( __tmp_64.as_pointer() ) , )
                }
            };
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_inc_5 ( LvalueRef::bind(out .as_pointer() ) , ) ;
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
pub fn remove_if_39(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    pred: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> bool>> =
        Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        (*pred.borrow()).call({
            basic_string_convert_2(LvalueRef::bind(
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ))
        })
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(out, RandomAccessIterator<Vec<i8>>, |out| {
        Constructor::construct(out.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !({
                (*pred.borrow()).call({
                    basic_string_convert_2(LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ))
                })
            }) {
                match (
                    (Indirection::indirection((out.as_pointer()).bind_lvalue_const())).as_pointer(),
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ) {
                    (__tmp_66, __tmp_67) => {
                        __tmp_66.write(__tmp_67.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                    }
                };
                PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue()).as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), ((out.as_pointer()).bind_rvalue(),));
    return;
}
pub fn lower_bound_37(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
    comp: FnPtr<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let comp: Value<FnPtr<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>> =
        Rc::new(RefCell::new(comp));
    let mut n: isize = {
        temporary!(__tmp_68: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_68,
                Constructor::construct(
                    __tmp_68.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_69,
                Constructor::construct(
                    __tmp_69.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_49(
                ParameterObject::bind(__tmp_68.as_pointer()),
                ParameterObject::bind(__tmp_69.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(middle, RandomAccessIterator<i32>, |middle| {
            Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
        });
        {
            advance_47(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
        if {
            temporary!(__tmp_70: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_71: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_70,
                    Key::constructor_1(
                        __tmp_70.as_pointer(),
                        (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                            .as_pointer()
                            .read()
                    )
                );
                temporary!(
                    __tmp_71,
                    Key::constructor_1(__tmp_71.as_pointer(), value.read())
                );
                (*comp.borrow()).call(
                    LvalueRef::bind(__tmp_70.as_pointer()),
                    LvalueRef::bind(__tmp_71.as_pointer()),
                )
            }
        } {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn sort_27(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    comp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<
        FnPtr<
            fn(
                std_basic_string_view_char__std_char_traits_char__,
                std_basic_string_view_char__std_char_traits_char__,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_72: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_72,
                Constructor::construct(
                    __tmp_72.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_73,
                Constructor::construct(
                    __tmp_73.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_50(
                ParameterObject::bind(__tmp_72.as_pointer()),
                ParameterObject::bind(__tmp_73.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn sort_28(
    first: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    last: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    comp: FnPtr<fn(LvalueRef<Const<Vec<i8>>>, LvalueRef<Const<Vec<i8>>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>, LvalueRef<Const<Vec<i8>>>) -> bool>> =
        Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_74: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_74,
                Constructor::construct(
                    __tmp_74.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_75,
                Constructor::construct(
                    __tmp_75.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_51(
                ParameterObject::bind(__tmp_74.as_pointer()),
                ParameterObject::bind(__tmp_75.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn sort_30(
    first: ParameterObject<RandomAccessIterator<Feet>>,
    last: ParameterObject<RandomAccessIterator<Feet>>,
    comp: FnPtr<fn(Meters, Meters) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<fn(Meters, Meters) -> bool>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_76: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_76,
                Constructor::construct(
                    __tmp_76.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_77,
                Constructor::construct(
                    __tmp_77.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_52(
                ParameterObject::bind(__tmp_76.as_pointer()),
                ParameterObject::bind(__tmp_77.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn sort_31(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>> =
        Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_78: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_78,
                Constructor::construct(
                    __tmp_78.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_79,
                Constructor::construct(
                    __tmp_79.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_53(
                ParameterObject::bind(__tmp_78.as_pointer()),
                ParameterObject::bind(__tmp_79.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn sort_41(
    first: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    last: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    mut comp: Less_4,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_80: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_80,
                Constructor::construct(
                    __tmp_80.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_81,
                Constructor::construct(
                    __tmp_81.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_54(
                ParameterObject::bind(__tmp_80.as_pointer()),
                ParameterObject::bind(__tmp_81.as_pointer()),
                comp,
            )
        }
    };
}
pub fn sort_42(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    mut comp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_82: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_83: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_82,
                Constructor::construct(
                    __tmp_82.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_83,
                Constructor::construct(
                    __tmp_83.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_55(
                ParameterObject::bind(__tmp_82.as_pointer()),
                ParameterObject::bind(__tmp_83.as_pointer()),
                (comp).clone(),
            )
        }
    };
}
pub fn sort_43(
    first: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    last: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    comp: ParameterObject<std_function_bool__std_basic_string_char___std_basic_string_char___>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp = comp.as_pointer();
    {
        temporary!(__tmp_84: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_85: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_86: Value<std_function_bool__std_basic_string_char___std_basic_string_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_84,
                Constructor::construct(
                    __tmp_84.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_85,
                Constructor::construct(
                    __tmp_85.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_86,
                std_function_bool__std_basic_string_char___std_basic_string_char___::constructor_3(
                    __tmp_86.as_pointer(),
                    LvalueRef::bind((comp).clone())
                )
            );
            stable_sort_generic_56(
                ParameterObject::bind(__tmp_84.as_pointer()),
                ParameterObject::bind(__tmp_85.as_pointer()),
                ParameterObject::bind(__tmp_86.as_pointer()),
            )
        }
    };
}
pub fn sort_44(mut first: Ptr<i32>, mut last: Ptr<i32>, comp: FnPtr<fn(Key, Key) -> bool>) {
    let comp: Value<FnPtr<fn(Key, Key) -> bool>> = Rc::new(RefCell::new(comp));
    {
        stable_sort_generic_57((first).clone(), (last).clone(), {
            (*comp.borrow()).copy_from()
        })
    };
}
pub fn stable_sort_generic_29(
    first: ParameterObject<RandomAccessIterator<Feet>>,
    last: ParameterObject<RandomAccessIterator<Feet>>,
    comp: FnPtr<fn(LvalueRef<Const<Meters>>, LvalueRef<Const<Meters>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<fn(LvalueRef<Const<Meters>>, LvalueRef<Const<Meters>>) -> bool>> =
        Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_87: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_88: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_87, Constructor::construct( __tmp_87.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_88, Constructor::construct( __tmp_88.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< FnPtr<fn(LvalueRef<Const<Meters >>,LvalueRef<Const<Meters >>,) -> bool > > = comp .as_pointer() ;
} , | a: LvalueRef<Const<Feet >>, b: LvalueRef<Const<Feet >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return { temporary!(__tmp_89: Value<Meters > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_90: Value<Meters > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_89 = Rc::new(RefCell::new(  { Feet::to_Meters ( LvalueRef::bind((a ).clone()) , ) }   ))); temporary!(__tmp_90 = Rc::new(RefCell::new(  { Feet::to_Meters ( LvalueRef::bind((b ).clone()) , ) }   ))); (*comp.upgrade().deref()) .call ( LvalueRef ::bind ( __tmp_89.as_pointer() ) , LvalueRef ::bind ( __tmp_90.as_pointer() ) , ) }   } ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn stable_sort_generic_50(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    comp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<
        FnPtr<
            fn(
                std_basic_string_view_char__std_char_traits_char__,
                std_basic_string_view_char__std_char_traits_char__,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_91: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_92: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_91,
                Constructor::construct(
                    __tmp_91.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_92,
                Constructor::construct(
                    __tmp_92.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(lambda!(
                {
                    let comp: Ptr<
                        FnPtr<
                            fn(
                                std_basic_string_view_char__std_char_traits_char__,
                                std_basic_string_view_char__std_char_traits_char__,
                            ) -> bool,
                        >,
                    > = comp.as_pointer();
                },
                |a: LvalueRef<Const<Vec<i8>>>, b: LvalueRef<Const<Vec<i8>>>| -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        (*comp.upgrade().deref())
                            .call({ basic_string_convert_2(LvalueRef::bind((a).clone())) }, {
                                basic_string_convert_2(LvalueRef::bind((b).clone()))
                            })
                    };
                }
            ))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
}
pub fn stable_sort_generic_51(
    first: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    last: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    comp: FnPtr<fn(LvalueRef<Const<Vec<i8>>>, LvalueRef<Const<Vec<i8>>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>, LvalueRef<Const<Vec<i8>>>) -> bool>> =
        Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_93: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_94: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_93, Constructor::construct( __tmp_93.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_94, Constructor::construct( __tmp_94.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< FnPtr<fn(LvalueRef<Const<Vec<i8> >>,LvalueRef<Const<Vec<i8> >>,) -> bool > > = comp .as_pointer() ;
} , | a: LvalueRef<Const<Ptr< i8 > >>, b: LvalueRef<Const<Ptr< i8 > >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return { temporary!(__tmp_95: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_96: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_95 = Rc::new(RefCell::new({let mut __bytes = ( a.read()  ).to_c_bytes(); __bytes.push(0); __bytes} ))); temporary!(__tmp_96 = Rc::new(RefCell::new({let mut __bytes = ( b.read()  ).to_c_bytes(); __bytes.push(0); __bytes} ))); (*comp.upgrade().deref()) .call ( LvalueRef ::bind ( __tmp_95.as_pointer() ) , LvalueRef ::bind ( __tmp_96.as_pointer() ) , ) }   } ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn stable_sort_generic_52(
    first: ParameterObject<RandomAccessIterator<Feet>>,
    last: ParameterObject<RandomAccessIterator<Feet>>,
    comp: FnPtr<fn(Meters, Meters) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<fn(Meters, Meters) -> bool>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_97: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<RandomAccessIterator<Feet> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_97,
                Constructor::construct(
                    __tmp_97.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_98,
                Constructor::construct(
                    __tmp_98.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(lambda!(
                {
                    let comp: Ptr<FnPtr<fn(Meters, Meters) -> bool>> = comp.as_pointer();
                },
                |a: LvalueRef<Const<Feet>>, b: LvalueRef<Const<Feet>>| -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        (*comp.upgrade().deref())
                            .call({ Feet::to_Meters(LvalueRef::bind((a).clone())) }, {
                                Feet::to_Meters(LvalueRef::bind((b).clone()))
                            })
                    };
                }
            ))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
}
pub fn stable_sort_generic_53(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    comp: FnPtr<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<fn(LvalueRef<Const<Key>>, LvalueRef<Const<Key>>) -> bool>> =
        Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_99: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_100: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_99, Constructor::construct( __tmp_99.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_100, Constructor::construct( __tmp_100.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< FnPtr<fn(LvalueRef<Const<Key >>,LvalueRef<Const<Key >>,) -> bool > > = comp .as_pointer() ;
} , | a: LvalueRef<Const<i32 >>, b: LvalueRef<Const<i32 >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return { temporary!(__tmp_101: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_102: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_101, Key::constructor_1(__tmp_101.as_pointer(),  a.read()  ) ); temporary!(__tmp_102, Key::constructor_1(__tmp_102.as_pointer(),  b.read()  ) ); (*comp.upgrade().deref()) .call ( LvalueRef ::bind ( __tmp_101.as_pointer() ) , LvalueRef ::bind ( __tmp_102.as_pointer() ) , ) }   } ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn stable_sort_generic_54(
    first: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    last: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    comp: Less_4,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<Less_4> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_103: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_104: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_103, Constructor::construct( __tmp_103.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_104, Constructor::construct( __tmp_104.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< Less_4 > = comp .as_pointer() ;
} , | a: LvalueRef<Const<Ptr< i8 > >>, b: LvalueRef<Const<Ptr< i8 > >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return { temporary!(__tmp_105: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_106: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_105 = Rc::new(RefCell::new({let mut __bytes = ( a.read()  ).to_c_bytes(); __bytes.push(0); __bytes} ))); temporary!(__tmp_106 = Rc::new(RefCell::new({let mut __bytes = ( b.read()  ).to_c_bytes(); __bytes.push(0); __bytes} ))); Less_4 :: operator_call ( LvalueRef::bind((comp ).clone()) , LvalueRef ::bind ( __tmp_105.as_pointer() ) , LvalueRef ::bind ( __tmp_106.as_pointer() ) , ) }   } ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn stable_sort_generic_55(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    comp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<
        FnPtr<
            fn(
                std_basic_string_view_char__std_char_traits_char__,
                std_basic_string_view_char__std_char_traits_char__,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_107: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_107,
                Constructor::construct(
                    __tmp_107.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_108,
                Constructor::construct(
                    __tmp_108.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(lambda!(
                {
                    let comp: Ptr<
                        FnPtr<
                            fn(
                                std_basic_string_view_char__std_char_traits_char__,
                                std_basic_string_view_char__std_char_traits_char__,
                            ) -> bool,
                        >,
                    > = comp.as_pointer();
                },
                |a: LvalueRef<Const<Vec<i8>>>, b: LvalueRef<Const<Vec<i8>>>| -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        let __callee = comp.read();
                        __callee.call({ basic_string_convert_2(LvalueRef::bind((a).clone())) }, {
                            basic_string_convert_2(LvalueRef::bind((b).clone()))
                        })
                    };
                }
            ))))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
}
pub fn stable_sort_generic_56(
    first: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    last: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    comp: ParameterObject<std_function_bool__std_basic_string_char___std_basic_string_char___>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp = comp.as_pointer();
    {
        temporary!(__tmp_109: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_110: Value<RandomAccessIterator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_109, Constructor::construct( __tmp_109.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_110, Constructor::construct( __tmp_110.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< std_function_bool__std_basic_string_char___std_basic_string_char___ > = (comp ).clone() ;
} , | a: LvalueRef<Const<Ptr< i8 > >>, b: LvalueRef<Const<Ptr< i8 > >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return { temporary!(__tmp_111: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_112: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_111 = Rc::new(RefCell::new({let mut __bytes = ( a.read()  ).to_c_bytes(); __bytes.push(0); __bytes} ))); temporary!(__tmp_112 = Rc::new(RefCell::new({let mut __bytes = ( b.read()  ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_function_bool__std_basic_string_char___std_basic_string_char___ :: operator_call ( LvalueRef::bind((comp ).clone()) , ParameterObject::bind(__tmp_111.as_pointer()) , ParameterObject::bind(__tmp_112.as_pointer()) , ) }   } ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn stable_sort_generic_57(
    mut first: Ptr<i32>,
    mut last: Ptr<i32>,
    comp: FnPtr<fn(Key, Key) -> bool>,
) {
    let comp: Value<FnPtr<fn(Key, Key) -> bool>> = Rc::new(RefCell::new(comp));
    stable_sort(
        ((Rc::new(RefCell::new((first).clone()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((last).clone()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(lambda!(
            {
                let comp: Ptr<FnPtr<fn(Key, Key) -> bool>> = comp.as_pointer();
            },
            |a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>| -> bool {
                let a = a.const_cast();
                let b = b.const_cast();
                return {
                    (*comp.upgrade().deref()).call(
                        {
                            let __v: Value<Key> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Key::constructor_1(__v.as_pointer(), a.read());
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<Key> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            Key::constructor_1(__v.as_pointer(), b.read());
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                };
            }
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
}
pub fn max_45(
    a: Ptr<i8>,
    b: Ptr<i8>,
    comp: FnPtr<fn(ParameterObject<Vec<i8>>, ParameterObject<Vec<i8>>) -> bool>,
) -> Ptr<i8> {
    let comp: Value<FnPtr<fn(ParameterObject<Vec<i8>>, ParameterObject<Vec<i8>>) -> bool>> =
        Rc::new(RefCell::new(comp));
    return if {
        temporary!(__tmp_113: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_114: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_113 = Rc::new(RefCell::new({
                    let mut __bytes = (a).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            temporary!(
                __tmp_114 = Rc::new(RefCell::new({
                    let mut __bytes = (b).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            (*comp.borrow()).call(
                ParameterObject::bind(__tmp_113.as_pointer()),
                ParameterObject::bind(__tmp_114.as_pointer()),
            )
        }
    } {
        (b).clone()
    } else {
        (a).clone()
    };
}
pub fn min_element_40(
    __return: Ptr<RandomAccessIterator<Ptr<i8>>>,
    first: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    last: ParameterObject<RandomAccessIterator<Ptr<i8>>>,
    comp: FnPtr<fn(ParameterObject<Vec<i8>>, ParameterObject<Vec<i8>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<fn(ParameterObject<Vec<i8>>, ParameterObject<Vec<i8>>) -> bool>> =
        Rc::new(RefCell::new(comp));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<Ptr<i8>>, |result| {
        Constructor::construct(result.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                temporary!(__tmp_115: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_116: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_115 = Rc::new(RefCell::new({
                            let mut __bytes =
                                ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                    .as_pointer()
                                    .read())
                                .to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    temporary!(
                        __tmp_116 = Rc::new(RefCell::new({
                            let mut __bytes = ((Indirection::indirection(
                                (result.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .read())
                            .to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    (*comp.borrow()).call(
                        ParameterObject::bind(__tmp_115.as_pointer()),
                        ParameterObject::bind(__tmp_116.as_pointer()),
                    )
                }
            } {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn accumulate_34(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
    op: FnPtr<fn(i64, LvalueRef<Const<Key>>) -> i32>,
) -> i32 {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let op: Value<FnPtr<fn(i64, LvalueRef<Const<Key>>) -> i32>> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_117: Value<Key > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                init = {
                    temporary!(
                        __tmp_117,
                        Key::constructor_1(
                            __tmp_117.as_pointer(),
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer()
                                .read()
                        )
                    );
                    (*op.borrow()).call((init) as i64, LvalueRef::bind(__tmp_117.as_pointer()))
                }
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return init;
}
pub fn allocator_allocate_58(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_59(
    self_: LvalueRef<CxxAllocator<Ptr<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Ptr<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Ptr<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_60(
    self_: LvalueRef<CxxAllocator<Feet>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Feet> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Feet> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_61(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_62(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_63(_a0: LvalueRef<Const<CxxAllocator<Ptr<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_64(_a0: LvalueRef<Const<CxxAllocator<Feet>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_65(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_66(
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
pub fn allocator_construct_67(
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
pub fn allocator_construct_68(
    _a0: LvalueRef<CxxAllocator<Ptr<i8>>>,
    mut object: Ptr<Ptr<i8>>,
    args: LvalueRef<Const<Ptr<i8>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<i8>>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_69(
    _a0: LvalueRef<CxxAllocator<Feet>>,
    mut object: Ptr<Feet>,
    args: LvalueRef<Const<Feet>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Feet>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_70(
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
pub fn allocator_construct_71(
    _a0: LvalueRef<CxxAllocator<Ptr<i8>>>,
    mut object: Ptr<Ptr<i8>>,
    args: RvalueRef<Ptr<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<i8>>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_72(
    _a0: LvalueRef<CxxAllocator<Feet>>,
    mut object: Ptr<Feet>,
    args: RvalueRef<Feet>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Feet>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_73(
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
pub fn allocator_destroy_74(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_75(_a0: LvalueRef<CxxAllocator<Ptr<i8>>>, mut object: Ptr<Ptr<i8>>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_76(_a0: LvalueRef<CxxAllocator<Feet>>, mut object: Ptr<Feet>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_77(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn type_info_of_5(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_78> = (*first_79.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_78 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_79.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_79.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_79.with(Value::clone).borrow(), info));
}
pub fn basic_string_convert_2(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.const_cast();
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            self_.decay(),
            { (*self_.upgrade().deref()).len() - 1 },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn char_traits_eq_24(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_23(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_78 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_78>,
}
thread_local!(
    static first_79: Value<Ptr<Node_78>> = Rc::new(RefCell::new(Ptr::<Node_78>::null()));
);
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<Vec<i8>>, Value<i32>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Invocable<(LvalueRef<Ptr<i8>>, LvalueRef<Ptr<i8>>)> for Less_4 {
    type InvocableResult = bool;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<Ptr<i8>>, LvalueRef<Ptr<i8>>)) -> bool {
        let (args_1, args_2) = __args;
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            temporary!(__tmp_118: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_119: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_118 = Rc::new(RefCell::new({
                        let mut __bytes = (args_1.read()).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                temporary!(
                    __tmp_119 = Rc::new(RefCell::new({
                        let mut __bytes = (args_2.read()).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                Self::operator_call(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind(__tmp_118.as_pointer()),
                    LvalueRef::bind(__tmp_119.as_pointer()),
                )
            }
        }
    }
}
impl Invocable<(LvalueRef<Ptr<i8>>, LvalueRef<Ptr<i8>>)>
    for std_function_bool__std_basic_string_char___std_basic_string_char___
{
    type InvocableResult = bool;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<Ptr<i8>>, LvalueRef<Ptr<i8>>)) -> bool {
        let (args_1, args_2) = __args;
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            temporary!(__tmp_120: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_121: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_120 = Rc::new(RefCell::new({
                        let mut __bytes = (args_1.read()).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                temporary!(
                    __tmp_121 = Rc::new(RefCell::new({
                        let mut __bytes = (args_2.read()).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                Self::operator_call(
                    LvalueRef::bind((f).clone()),
                    ParameterObject::bind(__tmp_120.as_pointer()),
                    ParameterObject::bind(__tmp_121.as_pointer()),
                )
            }
        }
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Feet {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___int___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Feet {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable for std_function_bool__std_basic_string_char___std_basic_string_char___ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_bool__std_basic_string_char___std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_function_bool__std_basic_string_char___std_basic_string_char___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_function_bool__std_basic_string_char___std_basic_string_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_function_unsigned_long__const_char_ptr__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_unsigned_long__const_char_ptr__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_unsigned_long__const_char_ptr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_unsigned_long__const_char_ptr__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
