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
        return ({ (a.read()) } == { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (&(*a.upgrade().deref())) == (&(*b.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_P_ {}
impl std_equal_to_P_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<P>>,
        b: LvalueRef<Const<P>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ P::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_double_ {}
impl std_equal_to_double_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<f64>>,
        b: LvalueRef<Const<f64>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } == { (b.read()) });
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
pub fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_1(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_1 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_hash_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_hash_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_hash_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_int_::constructor_1_2(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<P >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)> >>, args_1: RvalueRef<P >, args_2 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_2(__p.clone(), RvalueRef::bind((args_1 ).clone() ), (args_2 ).clone() ) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_6 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args_1 : Ptr< i8 > , args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p.clone(), (args_1 ).clone() , RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: LvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_2(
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
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: RvalueRef<i32>,
    args_3: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_2_3(
                __p.clone(),
                { (*args_1.upgrade().deref()) },
                RvalueRef::bind((args_2).clone()),
                RvalueRef::bind((args_3).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_4(
                __p.clone(),
                RvalueRef::bind((args_1).clone()),
                RvalueRef::bind((args_2).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    args: RvalueRef<(Value<i32>, Value<i32>)>,
) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_int__int__::constructor_1_5(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>
{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<f64>>>,
    args: LvalueRef<Const<f64>>,
) -> Ptr<std___cpp2rust_hash_node_double_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_hash_node_double_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_double_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_14 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: LvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_4(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_15 ( allocator: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)> >>, args: LvalueRef<(Value<P>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_3(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_16 ( allocator: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)> >>, args: RvalueRef<(Value<P>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1_4(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<i32>,
) -> Ptr<std___cpp2rust_hash_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_hash_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_int_::constructor_1_3(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_18(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Vec<i8>>,
) -> Ptr<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>
{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_19(
    allocator: LvalueRef<Const<CxxAllocator<f64>>>,
    args: LvalueRef<f64>,
) -> Ptr<std___cpp2rust_hash_node_double_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_hash_node_double_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_double_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_20(
    allocator: LvalueRef<Const<CxxAllocator<f64>>>,
    args: RvalueRef<f64>,
) -> Ptr<std___cpp2rust_hash_node_double_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_hash_node_double_ as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_double_::constructor_1_3(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
    mut object: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >,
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
pub fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_hash_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>>,
    mut object : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >,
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
pub fn __cpp2rust_delete_25(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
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
pub fn __cpp2rust_delete_26(
    allocator: LvalueRef<Const<CxxAllocator<f64>>>,
    mut object: Ptr<std___cpp2rust_hash_node_double_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_27(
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
pub fn __cpp2rust_copied_28(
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
pub fn __cpp2rust_copied_29(
    __return: Ptr<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_30(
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
pub fn __cpp2rust_copied_31(
    __return: Ptr<CxxAllocator<Vec<i8>>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_32(
    __return: Ptr<CxxAllocator<f64>>,
    allocator: LvalueRef<Const<CxxAllocator<f64>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_33(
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
pub fn __cpp2rust_same_allocator_34(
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
pub fn __cpp2rust_same_allocator_35(
    a: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_36(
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
pub fn __cpp2rust_same_allocator_37(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_38(
    a: LvalueRef<Const<CxxAllocator<f64>>>,
    b: LvalueRef<Const<CxxAllocator<f64>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_39(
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
pub fn __cpp2rust_takes_memory_40(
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
pub fn __cpp2rust_takes_memory_41(
    a: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_42(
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
pub fn __cpp2rust_takes_memory_43(
    a: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_44(
    a: LvalueRef<Const<CxxAllocator<f64>>>,
    b: LvalueRef<Const<CxxAllocator<f64>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_45(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_46(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_47(
    allocator: LvalueRef<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>,
    other: LvalueRef<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_48(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_49(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_50(
    allocator: LvalueRef<CxxAllocator<f64>>,
    other: LvalueRef<CxxAllocator<f64>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_51(
    allocator: LvalueRef<CxxAllocator<(Value<i32>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_52(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_53(
    allocator: LvalueRef<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_54(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_55(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_56(
    allocator: LvalueRef<CxxAllocator<f64>>,
    other: LvalueRef<Const<CxxAllocator<f64>>>,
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
        return (value as usize);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_double_ {}
impl std_hash_double_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, value: f64) -> usize {
        let this = this.const_cast();
        let value: Value<f64> = Rc::new(RefCell::new(value));
        return if ((*value.borrow()) != 0_f64) {
            ({
                __cpp2rust_hash_bytes_57(
                    (value.as_pointer()).reinterpret_cast::<u8>(),
                    ::std::mem::size_of::<f64>(),
                    (3339675911_u64 as usize),
                )
            })
        } else {
            0_usize
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
pub fn __cpp2rust_shift_mix_58(mut value: usize) -> usize {
    return (value ^ (value >> 47));
}
pub fn __cpp2rust_hash_bytes_57(mut bytes: Ptr<u8>, mut size: usize, mut seed: usize) -> usize {
    let mut mul: usize = (14313749767032793493_u64 as usize);
    let mut hash: usize = (seed ^ ((size).wrapping_mul(mul)));
    let mut i: usize = 0_usize;
    'loop_: while ((i).wrapping_add(8_usize) <= size) {
        'for_body: {
            let mut word: usize = 0_usize;
            {
                let mut j: usize = 8_usize;
                'loop_: while (j > 0_usize) {
                    'for_body: {
                        word = ({ (word << 8) } | {
                            ((elem!(bytes, ((i).wrapping_add(j)).wrapping_sub(1_usize)).read())
                                as usize)
                        });
                    }
                    j.prefix_dec();
                }
            }
            hash ^= ({ __cpp2rust_shift_mix_58((word).wrapping_mul(mul)) }).wrapping_mul(mul);
            hash = { (hash).wrapping_mul(mul) };
        }
        i = { (i).wrapping_add(8_usize) };
    }
    if (i < size) {
        let mut word: usize = 0_usize;
        {
            let mut j: usize = size;
            'loop_: while (j > i) {
                'for_body: {
                    word = ({ (word << 8) } | {
                        ((elem!(bytes, (j).wrapping_sub(1_usize)).read()) as usize)
                    });
                }
                j.prefix_dec();
            }
        }
        hash ^= word;
        hash = { (hash).wrapping_mul(mul) };
    }
    hash = ({ __cpp2rust_shift_mix_58(hash) }).wrapping_mul(mul);
    return ({ __cpp2rust_shift_mix_58(hash) });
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
pub struct std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___
{}
impl std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn key(value: LvalueRef<Const<Vec<i8>>>) -> LvalueRef<Const<Vec<i8>>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_double_ {}
impl std___cpp2rust_key_of_set_double_ {
    pub fn key(value: LvalueRef<Const<f64>>) -> LvalueRef<Const<f64>> {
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
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___
{}
impl
    std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    pub fn key(value: LvalueRef<Const<(Value<P>, Value<Vec<i8>>)>>) -> LvalueRef<Const<P>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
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
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<i32>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_21 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__int____std_pair_const_int__int___std_allocator_std_pair_const_int__int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<i32>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_22 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_int_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<i32>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __node_).write(Ptr::<std___cpp2rust_hash_node_int_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<i32>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_hash_node_int_> = this.with(|__s| __s.__node_.clone());
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<i32>> = this.with(|__s| __s.__allocator_.clone());
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind((other ).clone() )));
        ({
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__::swap(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(taken.as_pointer()),
            )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.__node_.clone())).is_null()) {
            ({
                __cpp2rust_delete_23(
                    LvalueRef::bind(this.with(|__s| __s.__allocator_.clone())),
                    this.with(|__s| __s.__node_.clone()),
                )
            });
        }
        {
            let __p = this.with(|__s| __s.__allocator_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ {
                __node_: Ptr::<std___cpp2rust_hash_node_int_>::null(),
                __allocator_: Ptr::<CxxAllocator<i32>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<P>, Value<Vec<i8>>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<P>, Value<Vec<i8>>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_24 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<P>, Value<Vec<i8>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<Vec<i8>> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<Vec<i8>>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<Vec<i8>> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_25 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { __node_ : Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() , __allocator_ : Ptr::<CxxAllocator<Vec<i8>>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_double_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<f64>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__ >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __node_).write(Ptr::<std___cpp2rust_hash_node_double_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<f64>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__ >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_hash_node_double_> = this.with(|__s| __s.__node_.clone());
        field!(this, __node_).write(other.with(|__s| __s.__node_.clone()));
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<f64>> = this.with(|__s| __s.__allocator_.clone());
        field!(this, __allocator_).write(other.with(|__s| __s.__allocator_.clone()));
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__ >,
    ) -> LvalueRef<
        std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__,
    > {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__::constructor_3(RvalueRef::bind((other ).clone() )));
        ({
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.__node_.clone())).is_null()) {
            ({
                __cpp2rust_delete_26(
                    LvalueRef::bind(this.with(|__s| __s.__allocator_.clone())),
                    this.with(|__s| __s.__node_.clone()),
                )
            });
        }
        {
            let __p = this.with(|__s| __s.__allocator_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__
{
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__ { __node_ : Ptr::<std___cpp2rust_hash_node_double_>::null() , __allocator_ : Ptr::<CxxAllocator<f64>>::null() , }
        }
    }
}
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_hash_iterator_int__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int___ { position : <std___cpp2rust_hash_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_int___int__std_allocator_int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______ { position : <std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { position : <std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_hash_iterator_double__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node:
        std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_double__true___std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double___ { position : <std___cpp2rust_hash_iterator_double__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_double___double__std_allocator_double__ >::default() , } } } }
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
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_4(this: Ptr<Self>, args_0: RvalueRef<i32>, args_1: RvalueRef<i32>) {
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((
            Rc::new(RefCell::new((args_0.read()))),
            Rc::new(RefCell::new((args_1.read()))),
        ));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_1_5(this: Ptr<Self>, args: RvalueRef<(Value<i32>, Value<i32>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct((field_ptr!(this, value)), (((args).clone()).bind_rvalue(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped, key: RvalueRef<i32>) {
        let key = key.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32);
        };
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__int__ {
    pub fn constructor_2_3(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: RvalueRef<i32>,
        args: RvalueRef<i32>,
    ) {
        let key = key.as_pointer();
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write((args.read()));
        };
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
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__int__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__>,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__int__> for std___cpp2rust_hash_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_hash_link>,
    ) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__int__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(
                std___cpp2rust_hash_node_std_pair_const_int__int__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args_0: Ptr< i8 > , args_1: RvalueRef<i32 >, ) { let args_1 = args_1.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); field!(this, value).write((Rc::new(RefCell::new(({let mut __bytes = (args_0 ).to_c_bytes(); __bytes.push(0); __bytes} ))), Rc::new(RefCell::new(((args_1.read()) )))) ); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_4(this: Ptr<Self>, args: LvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i32 ) ;
} ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ {  fn upcast(__p: Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > ) -> Ptr< std___cpp2rust_hash_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__> for std___cpp2rust_hash_link {  fn downcast(__p: Ptr< std___cpp2rust_hash_link > ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_hash_node_int_ {
    pub fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_hash_node_int_>) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_int_> for std___cpp2rust_hash_link {
    fn downcast(__p: Ptr<std___cpp2rust_hash_link>) -> Ptr<std___cpp2rust_hash_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(
                std___cpp2rust_hash_node_int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_2(this: Ptr<Self>, args_0: RvalueRef<P >, args_1: Ptr< i8 > , ) { let args_0 = args_0.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); field!(this, value).write((Rc::new(RefCell::new(({ (*args_0.upgrade().deref())  }))), Rc::new(RefCell::new(({let mut __bytes = (args_1 ).to_c_bytes(); __bytes.push(0); __bytes} )))) ); } }
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_3(this: Ptr<Self>, args: LvalueRef<(Value<P>, Value<Vec<i8>>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1_4(this: Ptr<Self>, args: RvalueRef<(Value<P>, Value<Vec<i8>>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<P >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((*key.upgrade().deref()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(vec![0] ) ;
} ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: (Value<P>, Value<Vec<i8>>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn upcast(__p: Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > ) -> Ptr< std___cpp2rust_hash_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___cpp2rust_hash_link {  fn downcast(__p: Ptr< std___cpp2rust_hash_link > ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) } }
impl std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Vec<i8>>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl Upcast<std___cpp2rust_hash_link>
    for std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_hash_link {  fn downcast(__p: Ptr< std___cpp2rust_hash_link > ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, code).write({ (*_a0.upgrade().deref()).code });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_hash_node_double_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<f64>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_hash_node_double_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<f64>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
impl std___cpp2rust_hash_node_double_ {
    pub fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<f64>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_node_double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    pub value: f64,
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_double_ {
    fn upcast(__p: Ptr<std___cpp2rust_hash_node_double_>) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_double_> for std___cpp2rust_hash_link {
    fn downcast(__p: Ptr<std___cpp2rust_hash_link>) -> Ptr<std___cpp2rust_hash_node_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(
                std___cpp2rust_hash_node_double_,
                __base
            ))
        })
    }
}
pub fn __cpp2rust_next_bucket_count_59(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_60.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_61.with(|rc| rc.borrow()[__idx0])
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
            primes_61.with(|rc| rc.borrow()[__idx0])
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
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i32>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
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
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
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
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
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
impl std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i32>);
    type Pointer = Ptr<(Value<i32>, Value<i32>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(
                    std___cpp2rust_hash_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_int__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_int__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_int__true_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<P>, Value<Vec<i8>>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type DifferenceType = isize ; type ValueType = (Value<P>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<P>, Value<Vec<i8>>) > ; type Reference = LvalueRef<(Value<P>, Value<Vec<i8>>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { type DifferenceType = isize ; type ValueType = (Value<P>, Value<Vec<i8>>) ; type Pointer = Ptr< (Value<P>, Value<Vec<i8>>) > ; type Reference = LvalueRef<Const<(Value<P>, Value<Vec<i8>>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_double__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_double__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<f64>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(
                    std___cpp2rust_hash_node_double_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_double__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_double__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_double__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_double__true_ {
    type DifferenceType = isize;
    type ValueType = f64;
    type Pointer = Ptr<f64>;
    type Reference = LvalueRef<Const<f64>>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_double__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_double__true_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
pub fn operator_eq_62(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_63(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_64(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_65(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_66(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_double__true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_double__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_67(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_68(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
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
impl std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_27 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn begin_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_25 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn erase_44 ( this: LvalueRef<Self> , mut position : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_hash_link > = position . __link_ .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) , ) } ) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_45 ( this: LvalueRef<Self> , first : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , last : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_67 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { { temporary!(__tmp_1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_0: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), (temporary!(__tmp_0, std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__tmp_0.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::erase_44 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))) )) )).bind_rvalue()).as_pointer() } ;
} return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_46 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
object!(range, ((Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>) ), |range| ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::equal_range_56 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::erase_45 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).0 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind({ ((*range.borrow()) ).1 .as_pointer()  })) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn find_52 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn find_53 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::constructor_2(__v.as_pointer(), (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); return ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__count_87_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
} pub fn equal_range_56 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut first : Ptr< std___cpp2rust_hash_link > = (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (first ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__after_equal_89_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , (first ).clone() , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )))) ) ;
return ;
;
} pub fn bucket_count ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . bucket_count_ ) ;
} pub fn rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut needed : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__buckets_for ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( 1_usize ) , ) } ) ;
;
;
count = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , if ( count < needed ) { needed } else { count } , ) } ) ;
if ( count != this .with(|__s| __s . bucket_count_ ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__rehash ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} } pub fn reserve ( this: LvalueRef<Self> , mut size : usize , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__buckets_for ( LvalueRef::bind(this.clone()) , size , ) } ) , ) } ) ;
} pub fn __key_of ( position : std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ , ) -> LvalueRef<Const<i32 >> { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ >  = Rc::new(RefCell::new(position)) ;
return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ).const_cast() ) ;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.as_pointer(); let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ;
;
;
'loop_: while ({ previous .with(|__s| __s . next .clone())  } != { (link ).clone() }) { previous = previous .with(|__s| __s . next .clone()) ;
} let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (next ).clone() , ) } ) } else { bucket } ;
;
;
if ( next_bucket != bucket ) { elem!(this .with(|__s| __s . buckets_ .clone()) , next_bucket ) .write( (previous ).clone() ) ;
} if ( ({ (previous ).clone() } == { ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() )  }) ) && ( ( ( ( next ).is_null() ) || ( ( next_bucket != bucket ) ) ) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} field!(previous , next) .write( (next ).clone() ) ;
field!(link , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_33 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_2: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_2 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_62 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_2.as_pointer() ) , ) } ) ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_59 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __buckets_for ( this: LvalueRef<Const<Self>> , mut size : usize , ) -> usize { let this = this.const_cast(); let mut count : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
let mut buckets : usize = ( count as usize ) ;
;
;
return if ( ( buckets as f64 ) < count ) { ( buckets ) . wrapping_add ( 1_usize ) } else { buckets } ;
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
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std_pair_const_int__int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_0 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std___cpp2rust_mapped_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<i32 >, args_2: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); let args_2 = args_2.as_pointer(); return ( { __cpp2rust_new_node_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , ) } ) ;
} fn __new_75_int_int ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_10 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_int__int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<i32>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_11 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __count_87_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.const_cast(); let key = key.const_cast(); let mut link : Ptr< std___cpp2rust_hash_link > = (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { count . prefix_inc () ;
link = link .with(|__s| __s . next .clone()) ;
} return count ;
} fn __find_88_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__int__>::null() ;
} fn __after_equal_89_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); 'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { link = link .with(|__s| __s . next .clone()) ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_51 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_39 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_45 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_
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
    hash_: StringHash,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write((*hash.upgrade().deref()) ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_28 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_3: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_3 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_63 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_3.as_pointer() ) , ) } ) ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_59 ( n , ) } ) ;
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
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.as_pointer(); let mut code : usize = StringHash::hash((&(*(( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().upgrade().deref()) )) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_88_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __find_88_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_52 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_40 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_46 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_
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
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<i32> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__insert_all_78_const_int_ptr ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , buckets , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_30 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn insert_35 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > , value: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_int_ > = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_36 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > , value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_int_ > = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn contains ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> bool { let this = this.const_cast(); let key = key.const_cast(); return ! ( ( ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).is_null() ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_int_ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_36 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_4: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_4 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_64 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , ) } ) ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_59 ( n , ) } ) ;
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
} ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_int_ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_int_ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_int_ > = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_int_ > = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__new_75_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_75_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __insert_all_78_const_int_ptr ( this: LvalueRef<Self> , mut first : Ptr< i32 > , mut last : Ptr< i32 > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { let __v: Value<(Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::insert_35 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
} ;
first . prefix_inc () ;
} } fn __find_88_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_int_>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_int_ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_int_>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_54 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_42 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_48 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_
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
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_int_ >>, allocator: LvalueRef<Const<CxxAllocator<i32> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__insert_all_78_const_int_ptr ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , buckets , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_30 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn insert_35 ( this: LvalueRef<Self> , value: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); let value = value.const_cast(); { return ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__insert_node ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__new_75_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn insert_36 ( this: LvalueRef<Self> , value: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); let value = value.as_pointer(); { return ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__insert_node ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn erase_44 ( this: LvalueRef<Self> , mut position : std___cpp2rust_hash_iterator_int__true_ , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); let mut next : Ptr< std___cpp2rust_hash_link > = position . __link_ .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__delete ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__detach ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , ) } ) , ) } ) ;
return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (next ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_45 ( this: LvalueRef<Self> , first : std___cpp2rust_hash_iterator_int__true_ , last : std___cpp2rust_hash_iterator_int__true_ , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); let first : Value<std___cpp2rust_hash_iterator_int__true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_hash_iterator_int__true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_64 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { MoveAssignable::move_assign((first .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::erase_44 ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , ) } ) ))).as_pointer()).bind_rvalue()).as_pointer() ;
} return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), { (*last.borrow()) . __link_ .clone() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn erase_46 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> usize { let this = this.as_pointer(); let key = key.const_cast(); let mut old_size : usize = this .with(|__s| __s . size_ ) ;
;
;
object!(range, ((Value<std___cpp2rust_hash_iterator_int__true_>, Value<std___cpp2rust_hash_iterator_int__true_>) ), |range| ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::equal_range_56 ( LvalueRef::bind(this.clone()) , range.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ); ;
;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::erase_45 ( LvalueRef::bind(this.clone()) , { ((*((*range.borrow()) ).0.borrow()) ).clone()  } , { ((*((*range.borrow()) ).1.borrow()) ).clone()  } , ) } ) ;
return ( old_size ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) ;
} pub fn equal_range_56 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_int__true_>, Value<std___cpp2rust_hash_iterator_int__true_>) > , key: LvalueRef<Const<i32 >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut first : Ptr< std___cpp2rust_hash_link > = (( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__find_88_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (first ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__after_equal_89_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , (first ).clone() , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )))) ) ;
return ;
;
} pub fn __detach ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.as_pointer(); let mut bucket : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ;
;
;
'loop_: while ({ previous .with(|__s| __s . next .clone())  } != { (link ).clone() }) { previous = previous .with(|__s| __s . next .clone()) ;
} let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut next_bucket : usize = if ! ( ( next ).is_null() ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , (next ).clone() , ) } ) } else { bucket } ;
;
;
if ( next_bucket != bucket ) { elem!(this .with(|__s| __s . buckets_ .clone()) , next_bucket ) .write( (previous ).clone() ) ;
} if ( ({ (previous ).clone() } == { ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() )  }) ) && ( ( ( ( next ).is_null() ) || ( ( next_bucket != bucket ) ) ) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} field!(previous , next) .write( (next ).clone() ) ;
field!(link , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_int_ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_36 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_5: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_5 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_64 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_5.as_pointer() ) , ) } ) ) } { 'for_body: { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__insert_node ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__new_75_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} std___cpp2rust_hash_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_59 ( n , ) } ) ;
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
} ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_int_ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); { let mut after : bool = ( ! ( true ) ) && ( ( this .with(|__s| __s . size_ ) <= 20_usize ) ) ;
;
;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__before ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ( previous ).is_null() { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , bucket , ) } ) ;
} else { if after { previous = previous .with(|__s| __s . next .clone()) ;
} field!(field!(node , __base), next) .write( previous .with(|__s| __s . next .clone()) ) ;
field!(previous , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
if ( ! ( ( node .with(|__s| __s . __base . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , node .with(|__s| __s . __base . next .clone()) , ) } )  } != { bucket  }) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , node .with(|__s| __s . __base . next .clone()) , ) } ) ) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} } } field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __before ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ;
;
;
if ( previous ).is_null() { return Ptr::<std___cpp2rust_hash_link>::null() ;
} 'loop_: while ( ! ( ( previous .with(|__s| __s . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , previous .with(|__s| __s . next .clone()) , ) } )  } == { bucket  }) ) { if ( ({ (previous .with(|__s| __s . next .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__key ( previous .with(|__s| __s . next .clone()) , ) } ) ).const_cast() ) , ) } ) ) { return previous ;
} previous = previous .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_link>::null() ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_int_ > , ) -> std___cpp2rust_hash_iterator_int__true_ { let this = this.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ return ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__attach ( LvalueRef::bind(this.clone()) , node , code , ) } ) ;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
if ( ! ( false ) ) && ( ! ( ( previous ).is_null() ) ) && ( ( previous_bucket == bucket ) ) { field!(link , next) .write( previous .with(|__s| __s . next .clone()) ) ;
field!(previous , next) .write( (link ).clone() ) ;
if ( ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } )  } != { bucket  }) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} } else { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_int_ > = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__new_75_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_75_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_17 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __insert_all_78_const_int_ptr ( this: LvalueRef<Self> , mut first : Ptr< i32 > , mut last : Ptr< i32 > , mut buckets : usize , ) { let this = this.as_pointer(); { let mut count : usize = ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__distance_84_const_int_ptr ( (first ).clone() , (last ).clone() , ) } ) ;
;
;
if ( buckets < count ) { buckets = count ;
} } ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::insert_35 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
first . prefix_inc () ;
} } fn __distance_84_const_int_ptr ( mut first : Ptr< i32 > , mut last : Ptr< i32 > , ) -> usize { { let mut count : usize = 0_usize ;
;
;
'loop_: while ({ (first ).clone() } != { (last ).clone() }) { count . prefix_inc () ;
first . prefix_inc () ;
} return count ;
} panic!("ub: non-void function does not return a value") } fn __find_88_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_int_ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_int_>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_int_ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_int_>(offset_of_field!(std___cpp2rust_hash_node_int_, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_int_>::null() ;
} fn __after_equal_89_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); 'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( { std_equal_to_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { link = link .with(|__s| __s . next .clone()) ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_54 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_42 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_48 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_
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
    hash_: PH,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_P_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<P>, Value<Vec<i8>>)>,
}
impl std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<PH >>, equal: LvalueRef<Const<std_equal_to_P_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<P>, Value<Vec<i8>>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_29 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_6: Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_6 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_68 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) } ) ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_struct_std_pair_const_struct_P__class_std_basic_string_char___ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<P >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_59 ( n , ) } ) ;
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
} ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > , ) { let this = this.as_pointer(); let mut code : usize = ( { PH :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__find_88_struct_P ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_struct_std_pair_const_struct_P__class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} pub fn emplace_42_struct_P_const_char__ref_arr2arr ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > , args_0: RvalueRef<P >, args_1 : Ptr< i8 > , ) { let this = this.as_pointer(); let args_0 = args_0.as_pointer(); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__insert_node ( LvalueRef::bind(this.clone()) , __return.clone() , ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_struct_P_const_char__ref_arr2arr ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (args_0 ).clone() ) , (args_1 ).clone() , ) } ) , ) } ) ;
return ;
;
} fn __new_75_struct_std___cpp2rust_mapped_struct_P ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<P >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_P_const_char__ref_arr2arr ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<P >, args_1 : Ptr< i8 > , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); return ( { __cpp2rust_new_node_5 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , (args_1 ).clone() , ) } ) ;
} fn __new_75_struct_std_pair_const_struct_P__class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<P>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_15 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_struct_P__class_std_basic_string_char___ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<P>, Value<Vec<i8>>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_16 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __find_88_struct_P ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<P >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_P_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_53 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_41 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_47 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_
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
    hash_: StringHash,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write((*hash.upgrade().deref()) ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_28 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn insert_36 ( this: LvalueRef<Self> , value: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let value = value.as_pointer(); { return ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__insert_node ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub fn equal_range_56 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut first : Ptr< std___cpp2rust_hash_link > = (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__find_88_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , { StringHash::hash((&(*key.upgrade().deref()) ))  } , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (first ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__after_equal_89_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , (first ).clone() , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )))) ) ;
return ;
;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_7: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_7 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_63 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , ) } ) ) } { 'for_body: { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__insert_node ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_59 ( n , ) } ) ;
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
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); { let mut after : bool = ( ! ( false ) ) && ( ( this .with(|__s| __s . size_ ) <= 20_usize ) ) ;
;
;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__before ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ( previous ).is_null() { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , bucket , ) } ) ;
} else { if after { previous = previous .with(|__s| __s . next .clone()) ;
} field!(field!(node , __base), next) .write( previous .with(|__s| __s . next .clone()) ) ;
field!(previous , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
if ( ! ( ( node .with(|__s| __s . __base . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this.clone()) , node .with(|__s| __s . __base . next .clone()) , ) } )  } != { bucket  }) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this.clone()) , node .with(|__s| __s . __base . next .clone()) , ) } ) ) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
} } } field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __before ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
let mut previous : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ;
;
;
if ( previous ).is_null() { return Ptr::<std___cpp2rust_hash_link>::null() ;
} 'loop_: while ( ! ( ( previous .with(|__s| __s . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this.clone()) , previous .with(|__s| __s . next .clone()) , ) } )  } == { bucket  }) ) { if ( ({ (previous .with(|__s| __s . next .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__key ( previous .with(|__s| __s . next .clone()) , ) } ) ).const_cast() ) , ) } ) ) { return previous ;
} previous = previous .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_link>::null() ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut code : usize = StringHash::hash((&(*(( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().upgrade().deref()) )) ;
;
;
{ return ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__attach ( LvalueRef::bind(this.clone()) , node , code , ) } ) ;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
if ( ! ( false ) ) && ( ! ( ( previous ).is_null() ) ) && ( ( previous_bucket == bucket ) ) { field!(link , next) .write( previous .with(|__s| __s . next .clone()) ) ;
field!(previous , next) .write( (link ).clone() ) ;
if ( ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } )  } != { bucket  }) ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} } else { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__new_75_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} pub fn emplace_42_const_char__ref_arr2arr_int ( this: LvalueRef<Self> , args_0 : Ptr< i8 > , args_1: RvalueRef<i32 >, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let args_1 = args_1.as_pointer(); return ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__insert_node ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__new_75_const_char__ref_arr2arr_int ( LvalueRef::bind(this.clone()) , (args_0 ).clone() , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_const_char__ref_arr2arr_int ( this: LvalueRef<Const<Self>> , args_0 : Ptr< i8 > , args_1: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args_1 = args_1.as_pointer(); return ( { __cpp2rust_new_node_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (args_0 ).clone() , RvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_14 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __find_88_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} fn __after_equal_89_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut link : Ptr< std___cpp2rust_hash_link > , ) -> Ptr< std___cpp2rust_hash_link > { let this = this.const_cast(); let key = key.const_cast(); 'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { link = link .with(|__s| __s . next .clone()) ;
} return link ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_52 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_40 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_46 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_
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
    hash_: StringHash,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, allocator: LvalueRef<Const<CxxAllocator<Vec<i8>> >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write((*hash.upgrade().deref()) ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_31 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn insert_36 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_>, Value<bool>) > , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut code : usize = StringHash::hash((&(*(( { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast().upgrade().deref()) )) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__find_88_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__attach ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__new_75_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_37 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_8: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_8 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_65 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_8.as_pointer() ) , ) } ) ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__new_75_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ref!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_59 ( n , ) } ) ;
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
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.as_pointer(); let mut code : usize = StringHash::hash((&(*(( { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) } ) ).const_cast().upgrade().deref()) )) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__find_88_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char___::key ( LvalueRef ::bind ( field_ref!(node , value).as_pointer() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__new_75_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ref!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_75_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __find_88_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_55 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_43 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_49 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_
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
    hash_: std_hash_double_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_double_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<f64>,
}
impl std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<f64> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_double_ >>, equal: LvalueRef<Const<std_equal_to_double_ >>, allocator: LvalueRef<Const<CxxAllocator<f64> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() ); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__insert_all_78_const_double_ptr ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , buckets , ) } ) ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { __cpp2rust_copied_32 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_double__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_double__true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_double__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_double__true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn insert_35 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_double__true_>, Value<bool>) > , value: LvalueRef<Const<f64 >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize = ( { std_hash_double_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_double_ > = ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__find_88_double ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( (value ).clone() ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_double__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__attach ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__new_75_const_double_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_double_ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_26 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_38 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} else { { let position : Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_9: Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_9 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::end_24 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_66 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_9.as_pointer() ) , ) } ) ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_double__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() , ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__new_75_double ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_hash_iterator_double__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_double__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<f64 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_59 ( n , ) } ) ;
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
} ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_double_ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_double__true_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_double__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_double__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_double_ > , ) { let this = this.as_pointer(); let mut code : usize = ( { std_hash_double_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , ((( { std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast().read()) , ) } ) ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_double_ > = ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__find_88_double ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_set_double_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , code , ) } ) ;
;
;
if ! ( found ).is_null() { ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_double__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_double__true_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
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
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) , ) } ) ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_double_ > = ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__new_75_double_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) , value) ) , ) } ) ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __new_75_const_double_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<f64 >>, ) -> Ptr< std___cpp2rust_hash_node_double_ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_13 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_double_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<f64 >, ) -> Ptr< std___cpp2rust_hash_node_double_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_19 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_double ( this: LvalueRef<Const<Self>> , args: RvalueRef<f64 >, ) -> Ptr< std___cpp2rust_hash_node_double_ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_20 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __insert_all_78_const_double_ptr ( this: LvalueRef<Self> , mut first : Ptr< f64 > , mut last : Ptr< f64 > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
'loop_: while ({ (first ).clone() } != { (last ).clone() }) { { let __v: Value<(Value<std___cpp2rust_hash_iterator_double__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::insert_35 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
} ;
first . prefix_inc () ;
} } fn __find_88_double ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<f64 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_double_ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_double_>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_double_ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_double_>(offset_of_field!(std___cpp2rust_hash_node_double_, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_double_ :: operator_call ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_double_>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { __cpp2rust_copy_allocator_56 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_44 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_50 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} else { ( { std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
pub fn __cpp2rust_unordered_unique_equal_69(
    a: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
    b: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(field_ptr!(a , __base) ) , )
        })
    } != {
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(field_ptr!(b , __base) ) , )
        })
    }) {
        return false;
    }
    {
        let i: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_22 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                }),
            ),
        );
        'loop_: while {
            temporary!(__tmp_10: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_25 ( LvalueRef::bind(field_ptr!(a , __base) ) , )
                        })
                    ))
                );
                operator_eq_67(
                    LvalueRef::bind(i.as_pointer()),
                    LvalueRef::bind(__tmp_10.as_pointer()),
                )
            })
        } {
            'for_body: {
                let j: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_> =
                    Rc::new(RefCell::new(
                        ({
                            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::find_53 ( LvalueRef::bind(field_ptr!(b , __base) ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__key_of ( { ((*i.borrow()) ).clone()  } , ) } ) ).const_cast() ) , )
                        }),
                    ));
                if {
                    temporary!(__tmp_11: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ( ( { temporary!(__tmp_11 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_25 ( LvalueRef::bind(field_ptr!(b , __base) ) , ) } ) ))); operator_eq_67 ( LvalueRef ::bind ( j .as_pointer() ) , LvalueRef ::bind ( __tmp_11.as_pointer() ) , ) } ) ) || ( ! ( ( Cpp17EqualityComparable::is_equal(((( { std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) } ) ).const_cast() ).bind_lvalue_const(), ((( { std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ :: operator_deref ( LvalueRef::bind(j .as_pointer() ) , ) } ) ).const_cast() ).bind_lvalue_const()) ) ) )
                } {
                    return false;
                }
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___true_::operator_inc_6(
                LvalueRef::bind(i.as_pointer()),
            );
        }
    }
    return true;
}
libcc2rs::shared_static!(
    static small_60: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
libcc2rs::shared_static!(
    static primes_61: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_> for std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ {  fn upcast(__p: Ptr< std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ > ) -> Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___> for std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_ > ) -> Ptr< std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___>(offset_of_field!(std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___, __base))) } }
impl std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_12: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_13: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_14: Value<CxxAllocator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<i32 >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_15: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node = ( { temporary!(__tmp_15 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_15.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) } ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub fn at_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) , ) } ) ;
;
;
if ( node ).is_null() { std::process::abort() ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_8_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , key: RvalueRef<i32 >, args: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let args = args.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( { temporary!(__tmp_16: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , ( { temporary!(__tmp_16 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_75_struct_std___cpp2rust_mapped_int_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_16.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) , code , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} pub fn insert_or_assign_9_int ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>, Value<bool>) > , key: RvalueRef<i32 >, value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let value = value.as_pointer(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__int__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__find_88_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ! ( node ).is_null() { (*((*node .upgrade().deref()) . value ).1.borrow_mut()) = (value.read()) ;
__return .write ( (Rc::new(RefCell::new(({ let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::__new_75_int_int ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( (key ).clone() ) , RvalueRef ::bind ( (value ).clone() ) , ) } ) , code , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_> for std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ {  fn upcast(__p: Ptr< std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > ) -> Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > ) -> Ptr< std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___>(offset_of_field!(std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base))) } }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_17: Value<StringHash > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_18: Value<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_19: Value<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(StringHash ))) ), LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = StringHash::hash((&(*key.upgrade().deref()) )) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_88_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_20: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node = ( { temporary!(__tmp_20 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_20.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) } ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub fn at_4 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<i32 > { let this = this.as_pointer(); let key = key.const_cast(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_88_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , { StringHash::hash((&(*key.upgrade().deref()) ))  } , ) } ) ;
;
;
if ( node ).is_null() { std::process::abort() ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl Upcast<std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_> for std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ {  fn upcast(__p: Ptr< std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ > ) -> Ptr< std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____> for std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ > ) -> Ptr< std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____>(offset_of_field!(std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____, __base))) } }
impl std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_21: Value<PH > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_22: Value<std_equal_to_P_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_23: Value<CxxAllocator<(Value<P>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(<PH >::default() ))) ), LvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(<std_equal_to_P_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<P >, ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); let key = key.as_pointer(); let mut code : usize = ( { PH :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__find_88_struct_P ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_24: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));node = ( { temporary!(__tmp_24 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__new_75_struct_std___cpp2rust_mapped_struct_P ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_24.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) } ) } ;
( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
pub fn operator_eq_70(
    a: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
    b: LvalueRef<Const<std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_unordered_unique_equal_69(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_> for std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ {  fn upcast(__p: Ptr< std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > ) -> Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_ > ) -> Ptr< std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___>(offset_of_field!(std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___, __base))) } }
impl std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_25: Value<StringHash > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_26: Value<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_27: Value<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(StringHash ))) ), LvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ , }
impl Upcast<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_> for std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ {  fn upcast(__p: Ptr< std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ > ) -> Ptr< std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__> for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_ > ) -> Ptr< std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__>(offset_of_field!(std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__, __base))) } }
impl std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<i32>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_int_>>,
        __a3: LvalueRef<Const<std_equal_to_int_>>,
        __a4: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let __a0 = __a0.as_pointer();
        let __a2 = __a2.const_cast();
        let __a3 = __a3.const_cast();
        let __a4 = __a4.const_cast();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_> for std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ {  fn upcast(__p: Ptr< std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > ) -> Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_ > ) -> Ptr< std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>(offset_of_field!(std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____, __base))) } }
impl std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_1(this: Ptr<Self>, ) { { temporary!(__tmp_28: Value<StringHash > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_29: Value<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_30: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_1(field_ptr!(this, __base), 0_usize , LvalueRef::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(StringHash ))) ), LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(<std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ , }
impl Upcast<std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_> for std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ {  fn upcast(__p: Ptr< std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ > ) -> Ptr< std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__> for std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_ > ) -> Ptr< std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__>(offset_of_field!(std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__, __base))) } }
impl std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__ >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<f64>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_double_>>,
        __a3: LvalueRef<Const<std_equal_to_double_>>,
        __a4: LvalueRef<Const<CxxAllocator<f64>>>,
    ) {
        let __a0 = __a0.as_pointer();
        let __a2 = __a2.const_cast();
        let __a3 = __a3.const_cast();
        let __a4 = __a4.const_cast();
        std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ , }
impl Upcast<std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_> for std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ {  fn upcast(__p: Ptr< std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ > ) -> Ptr< std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__> for std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_ > ) -> Ptr< std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__>(offset_of_field!(std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__, __base))) } }
impl std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_13(
        this: Ptr<Self>,
        __a0: ParameterObject<CxxInitializerList<i32>>,
        mut __a1: usize,
        __a2: LvalueRef<Const<std_hash_int_>>,
        __a3: LvalueRef<Const<std_equal_to_int_>>,
        __a4: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let __a0 = __a0.as_pointer();
        let __a2 = __a2.const_cast();
        let __a3 = __a3.const_cast();
        let __a4 = __a4.const_cast();
        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl P {
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.x) } == { o.with(|__s| __s.x) })
            && ({ this.with(|__s| __s.y) } == { o.with(|__s| __s.y) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct PH {}
impl PH {
    pub fn operator_call(this: LvalueRef<Const<Self>>, p: LvalueRef<Const<P>>) -> usize {
        let this = this.const_cast();
        let p = p.const_cast();
        return (({ (p.with(|__s| __s.x) * 31) } + { p.with(|__s| __s.y) }) as usize);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(u, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_1());
    {
        temporary!(__tmp_31: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_31 = Rc::new(RefCell::new(4 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_31.as_pointer() ) , ) } ) ).as_pointer() .write( 5 )
    };
    {
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_32 = Rc::new(RefCell::new(1 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_32.as_pointer() ) , ) } ) ).as_pointer() .write( 2 )
    };
    {
        temporary!(__tmp_33: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_33 = Rc::new(RefCell::new(4 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_33.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| { __v. prefix_inc (); })
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 60) {
            'for_body: {
                {
                    temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        (( { temporary!(__tmp_34 = Rc::new(RefCell::new(( i * 7 ) ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(u .as_pointer() ) , RvalueRef ::bind ( __tmp_34.as_pointer() ) , ) } ) ).as_pointer().with_mut(|__v| *__v = *__v + i )
                    }
                };
            }
            i.postfix_inc();
        }
    }
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                }),
            ));
        let __end1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                }),
            ),
        );
        'loop_: while !({
            operator_eq_62(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let __decomp_71: Ptr<(Value<i32>, Value<i32>)> = ({
                    std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                let k: Ptr<i32> = ({
                    (*__decomp_71.upgrade().deref())
                        .get_value::<0>()
                        .as_pointer()
                });
                let v: Ptr<i32> = ({
                    (*__decomp_71.upgrade().deref())
                        .get_value::<1>()
                        .as_pointer()
                });
                printf!(b"%d:%d ", (k.read()), (v.read()));
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    printf!(
        b"%zu %zu\n",
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
        }),
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::bucket_count ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
        })
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 60) {
            'for_body: {
                {
                    temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(__tmp_35 = Rc::new(RefCell::new((i * 7))));
                        std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::erase_46 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_35.as_pointer() ) , )
                    })
                };
            }
            i += 2;
        }
    }
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                }),
            ));
        let __end1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                }),
            ),
        );
        'loop_: while !({
            operator_eq_62(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let p: Ptr<(Value<i32>, Value<i32>)> = ({
                    std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                printf!(b"%d ", (*(*p.upgrade().deref()).0.borrow()));
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    {
        temporary!(__tmp_36: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu\n",
            ({
                temporary!(__tmp_36 = Rc::new(RefCell::new(7)));
                std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::count ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_36.as_pointer() ) , )
            })
        )
    };
    let it: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> = Rc::new(
        RefCell::new({
            temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_37 = Rc::new(RefCell::new(21)));
                std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::find_52 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_37.as_pointer() ) , )
            })
        }),
    );
    if {
        temporary!(__tmp_38: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_38 = Rc::new(RefCell::new(
                    ({
                        std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
                    })
                ))
            );
            operator_eq_62(
                LvalueRef::bind(it.as_pointer()),
                LvalueRef::bind(__tmp_38.as_pointer()),
            )
        })
    } {
        printf!(
            b"%d\n",
            (*(*({
                std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_arrow(
                    LvalueRef::bind(it.as_pointer()),
                )
            })
            .upgrade()
            .deref())
            .1
            .borrow())
        );
    }
    object!(w, std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    let t: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"the"),
        Ptr::<i8>::from_string_literal(b"cat"),
        Ptr::<i8>::from_string_literal(b"the"),
        Ptr::<i8>::from_string_literal(b"dog"),
        Ptr::<i8>::from_string_literal(b"a"),
        Ptr::<i8>::from_string_literal(b"cat"),
        Ptr::<i8>::from_string_literal(b"the"),
    ])));
    {
        let __begin1: Value<Ptr<Ptr<i8>>> = Rc::new(RefCell::new(t.decay()));
        let __end1: Value<Ptr<Ptr<i8>>> = Rc::new(RefCell::new(t.decay().offset((7_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut s: Ptr<i8> = ((*__begin1.borrow()).read());
            {
                temporary!(__tmp_39: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                (( { temporary!(__tmp_39 = Rc::new(RefCell::new({let mut __bytes = (s ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_3 ( LvalueRef::bind(w .as_pointer() ) , RvalueRef ::bind ( __tmp_39.as_pointer() ) , ) } ) ).as_pointer() .with_mut(|__v| __v. postfix_inc ())
            };
        }
    }
    {
        let __begin1 : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_21 ( LvalueRef::bind(field_ptr!(w .as_pointer() , __base) ) , ) } ) )) ;
        let __end1 : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_24 ( LvalueRef::bind(field_ptr!(w .as_pointer() , __base) ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_63(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let p : Ptr< (Value<Vec<i8>>, Value<i32>) > = (( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer() ;
                printf!(
                    b"%s=%d ",
                    ({ (*p.upgrade().deref()).0.decay() }),
                    (*(*p.upgrade().deref()).1.borrow())
                );
            }
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_40: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" , ((( { temporary!(__tmp_40 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"the" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::at_4 ( LvalueRef::bind(w .as_pointer() ) , LvalueRef ::bind ( __tmp_40.as_pointer() ) , ) } ) ).as_pointer().read()) )
    };
    object!(
        s,
        (std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__),
        |s| {
            temporary!(__tmp_42: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_41: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_43: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_45: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unordered_set_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_13(s.clone(), ParameterObject::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_42 = Rc::new(RefCell::new(Box::<[_]>::from( [ 5 , 1 , 5 , 9 , 30 , ] ) ))).decay() ), 5) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_43 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    {
        temporary!(__tmp_46: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_hash_iterator_int__true_>, Value<bool>)> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_46 = Rc::new(RefCell::new(12)));
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::insert_36 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_46.as_pointer() ) , )
            });
        }
    };
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::begin_21 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::end_24 ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while !({
            operator_eq_64(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = (({
                    std___cpp2rust_hash_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read());
                printf!(b"%d ", x);
            }
            std___cpp2rust_hash_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    {
        temporary!(__tmp_47: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d%d\n",
            (({
                temporary!(__tmp_47 = Rc::new(RefCell::new(9)));
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::contains ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_47.as_pointer() ) , )
            }) as i32),
            (({
                temporary!(__tmp_48 = Rc::new(RefCell::new(2)));
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___true_::contains ( LvalueRef::bind(field_ptr!(s .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_48.as_pointer() ) , )
            }) as i32)
        )
    };
    object!(
        ms,
        (std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__),
        |ms| {
            temporary!(__tmp_50: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_49: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_51: Value<std_hash_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_52: Value<std_equal_to_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_53: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unordered_multiset_int__std_hash_int___std_equal_to_int___std_allocator_int__::constructor_13(ms.clone(), ParameterObject::bind(temporary!(__tmp_49 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_50 = Rc::new(RefCell::new(Box::<[_]>::from( [ 3 , 1 , 3 , 2 , 3 , ] ) ))).decay() ), 5) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(<std_hash_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(<std_equal_to_int_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i < 20) {
            'for_body: {
                {
                    temporary!(__tmp_54: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(__tmp_54 = Rc::new(RefCell::new((i % 6))));
                        std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::insert_36 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_54.as_pointer() ) , )
                    })
                };
            }
            i.postfix_inc();
        }
    }
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::begin_21 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::end_24 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while !({
            operator_eq_64(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = (({
                    std___cpp2rust_hash_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read());
                printf!(b"%d ", x);
            }
            std___cpp2rust_hash_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    {
        temporary!(__tmp_55: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu\n",
            ({
                temporary!(__tmp_55 = Rc::new(RefCell::new(3)));
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::erase_46 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , LvalueRef ::bind ( __tmp_55.as_pointer() ) , )
            })
        )
    };
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::begin_21 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<std___cpp2rust_hash_iterator_int__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_int__int__std___cpp2rust_key_of_set_int___std_hash_int___std_equal_to_int___std_allocator_int___false_::end_24 ( LvalueRef::bind(field_ptr!(ms .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while !({
            operator_eq_64(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = (({
                    std___cpp2rust_hash_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read());
                printf!(b"%d ", x);
            }
            std___cpp2rust_hash_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    printf!(b"\n");
    object!(pm, std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1());
    {
        temporary!(__tmp_57: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match ((( { temporary!(__tmp_57 = Rc::new(RefCell::new(P { x : 1 , y : 2 , } ))); std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_index_3 ( LvalueRef::bind(pm .as_pointer() ) , RvalueRef ::bind ( __tmp_57.as_pointer() ) , ) } ) ).as_pointer() ,) { (__tmp_56,) => { {let __s = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __tmp_56.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));} } }
    };
    {
        temporary!(__tmp_58: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_58 = Rc::new(RefCell::new(P { x: 3, y: 4 })));
                std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::emplace_42_struct_P_const_char__ref_arr2arr ( LvalueRef::bind(field_ptr!(pm .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_58.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"b" ) , )
            });
        }
    };
    {
        temporary!(__tmp_59: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%s %zu\n" , ((( { temporary!(__tmp_59 = Rc::new(RefCell::new(P { x : 3 , y : 4 , } ))); std_unordered_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_index_3 ( LvalueRef::bind(pm .as_pointer() ) , RvalueRef ::bind ( __tmp_59.as_pointer() ) , ) } ) ).as_pointer() .decay()) , ( { std___cpp2rust_hash_table_P__std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____std___cpp2rust_key_of_map_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____PH__std_equal_to_P___std_allocator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::size ( LvalueRef::bind(field_ptr!(pm .as_pointer() , __base) ) , ) } ) )
    };
    object!(mm, std_unordered_multimap_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    {
        temporary!(__tmp_60: Value<(Value<Vec<i8>>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_60 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(
                        ({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"k")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        })
                    )),
                    Rc::new(RefCell::new((1)))
                )))
            );
            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::insert_36 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_60.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_61: Value<(Value<Vec<i8>>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_61 = Rc::new(RefCell::new((
                    Rc::new(RefCell::new(
                        ({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"j")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        })
                    )),
                    Rc::new(RefCell::new((2)))
                )))
            );
            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::insert_36 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , RvalueRef ::bind ( __tmp_61.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_62: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_62 = Rc::new(RefCell::new(3)));
            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::emplace_42_const_char__ref_arr2arr_int ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , Ptr::<i8 >::from_string_literal(b"k" ) , RvalueRef ::bind ( __tmp_62.as_pointer() ) , )
        })
    };
    object!(r, ((Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>) ), |r| { temporary!(__tmp_63: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_63 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"k" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____false_::equal_range_56 ( LvalueRef::bind(field_ptr!(mm .as_pointer() , __base) ) , r.clone() , LvalueRef ::bind ( __tmp_63.as_pointer() ) , ) } )  });
    {
        let i : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(((*((*r.borrow()) ).0.borrow()) ).clone() )) ;
        'loop_: while !({
            operator_eq_63(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind({ (*r.borrow()).1.as_pointer() }),
            )
        }) {
            'for_body: {
                printf!( b"%d " , (*(( * ( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(i .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow()) );
            }
            std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(i .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    object!(u2, std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::constructor_3(LvalueRef::bind(u .as_pointer() )));
    printf!(
        b"%d ",
        (({
            operator_eq_70(
                LvalueRef::bind(u2.as_pointer()),
                LvalueRef::bind(u.as_pointer()),
            )
        }) as i32)
    );
    {
        temporary!(__tmp_64: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { temporary!(__tmp_64 = Rc::new(RefCell::new(1000 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___ :: operator_index_3 ( LvalueRef::bind(u2 .as_pointer() ) , RvalueRef ::bind ( __tmp_64.as_pointer() ) , ) } ) ).as_pointer() .write( 1 )
    };
    printf!(
        b"%d\n",
        (({
            operator_eq_70(
                LvalueRef::bind(u2.as_pointer()),
                LvalueRef::bind(u.as_pointer()),
            )
        }) as i32)
    );
    object!(
        res,
        (
            (
                Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>,
                Value<bool>
            )
        ),
        |res| {
            temporary!(__tmp_65: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_66: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_65 = Rc::new(RefCell::new(1000)));
                temporary!(__tmp_66 = Rc::new(RefCell::new(4)));
                std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::try_emplace_8_int ( LvalueRef::bind(u2 .as_pointer() ) , res.clone() , RvalueRef ::bind ( __tmp_65.as_pointer() ) , RvalueRef ::bind ( __tmp_66.as_pointer() ) , )
            })
        }
    );
    printf!(
        b"%d %d\n",
        { ((*(*res.borrow()).1.borrow()) as i32) },
        (*(*({
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_arrow(
                LvalueRef::bind({ (*res.borrow()).0.as_pointer() }),
            )
        })
        .upgrade()
        .deref())
        .1
        .borrow())
    );
    {
        temporary!(__tmp_67: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_67 = Rc::new(RefCell::new(1000)));
                temporary!(__tmp_68 = Rc::new(RefCell::new(9)));
                std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::insert_or_assign_9_int ( LvalueRef::bind(u2 .as_pointer() ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_67.as_pointer() ) , RvalueRef ::bind ( __tmp_68.as_pointer() ) , )
            });
        }
    };
    {
        temporary!(__tmp_69: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" , ((( { temporary!(__tmp_69 = Rc::new(RefCell::new(1000 ))); std_unordered_map_int__int__std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int___::at_4 ( LvalueRef::bind(u2 .as_pointer() ) , LvalueRef ::bind ( __tmp_69.as_pointer() ) , ) } ) ).as_pointer().read()) )
    };
    ({
        std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::reserve ( LvalueRef::bind(field_ptr!(u2 .as_pointer() , __base) ) , 500_usize , )
    });
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> =
            Rc::new(RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::begin_21 ( LvalueRef::bind(field_ptr!(u2 .as_pointer() , __base) ) , )
                }),
            ));
        let __end1: Value<std___cpp2rust_hash_iterator_std_pair_const_int__int___false_> = Rc::new(
            RefCell::new(
                ({
                    std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::end_24 ( LvalueRef::bind(field_ptr!(u2 .as_pointer() , __base) ) , )
                }),
            ),
        );
        'loop_: while !({
            operator_eq_62(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let p: Ptr<(Value<i32>, Value<i32>)> = ({
                    std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                printf!(b"%d ", (*(*p.upgrade().deref()).0.borrow()));
            }
            std___cpp2rust_hash_iterator_std_pair_const_int__int___false_::operator_inc_6(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    printf!(b"\n");
    assign!(u = RvalueRef(u2));
    printf!(
        b"%zu %zu\n",
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(field_ptr!(u .as_pointer() , __base) ) , )
        }),
        ({
            std___cpp2rust_hash_table_int__std_pair_const_int__int___std___cpp2rust_key_of_map_int__int___std_hash_int___std_equal_to_int___std_allocator_std_pair_const_int__int____true_::size ( LvalueRef::bind(field_ptr!(u2 .as_pointer() , __base) ) , )
        })
    );
    object!(vis, std_unordered_set_std_basic_string_char__std_char_traits_char___std_allocator_char____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while (i < 30) {
            'for_body: {
                {
                    temporary!(__tmp_70: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __v: Value<(Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            temporary!(
                                __tmp_70 = Rc::new(RefCell::new(
                                    (i * i)
                                        .format_into(&mut std::fmt::NumBuffer::new())
                                        .bytes()
                                        .map(|__b| __b as i8)
                                        .chain([0])
                                        .collect::<Vec<_>>()
                                ))
                            );
                            std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::insert_36 ( LvalueRef::bind(field_ptr!(vis .as_pointer() , __base) ) , __v.as_pointer() , RvalueRef ::bind ( __tmp_70.as_pointer() ) , )
                        });
                    }
                };
            }
            i.postfix_inc();
        }
    }
    {
        let __begin1 : Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::begin_21 ( LvalueRef::bind(field_ptr!(vis .as_pointer() , __base) ) , ) } ) )) ;
        let __end1 : Value<std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_basic_string_char__std_char_traits_char___std_allocator_char____std___cpp2rust_key_of_set_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____true_::end_24 ( LvalueRef::bind(field_ptr!(vis .as_pointer() , __base) ) , ) } ) )) ;
        'loop_: while !({
            operator_eq_65(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let x : Ptr< Vec<i8> > = (( { std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).const_cast() ;
                printf!(b"%s ", (x.decay()));
            }
            std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    printf!(b"\n");
    object!(
        ds,
        (std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__),
        |ds| {
            temporary!(__tmp_72: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_71: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_73: Value<std_hash_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_74: Value<std_equal_to_double_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_75: Value<CxxAllocator<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_unordered_set_double__std_hash_double___std_equal_to_double___std_allocator_double__::constructor_13(ds.clone(), ParameterObject::bind(temporary!(__tmp_71 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_72 = Rc::new(RefCell::new(Box::<[_]>::from( [ 1.5_f64 , 2.5_f64 , 0_f64 , ] ) ))).decay() ), 3) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(<std_hash_double_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_74 = Rc::new(RefCell::new(<std_equal_to_double_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_75 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    {
        let __begin1: Value<std___cpp2rust_hash_iterator_double__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::begin_21 ( LvalueRef::bind(field_ptr!(ds .as_pointer() , __base) ) , )
            }),
        ));
        let __end1: Value<std___cpp2rust_hash_iterator_double__true_> = Rc::new(RefCell::new(
            ({
                std___cpp2rust_hash_table_double__double__std___cpp2rust_key_of_set_double___std_hash_double___std_equal_to_double___std_allocator_double___true_::end_24 ( LvalueRef::bind(field_ptr!(ds .as_pointer() , __base) ) , )
            }),
        ));
        'loop_: while !({
            operator_eq_66(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut d: f64 = (({
                    std___cpp2rust_hash_iterator_double__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read());
                printf!(b"%g ", d);
            }
            std___cpp2rust_hash_iterator_double__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    printf!(b"\n");
    return 0;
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
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type IndirectionResult = LvalueRef<(Value<P>, Value<Vec<i8>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<P>, Value<Vec<i8>>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type IndirectionResult = LvalueRef<Const<Vec<i8> >>; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<Vec<i8> >> { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).const_cast() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_double__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_hash_iterator_double__true_ {
    type IndirectionResult = LvalueRef<Const<f64>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<f64>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_double__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_hash_iterator_double__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type IndirectionResult = LvalueRef<Const<(Value<i32>, Value<i32>)>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<(Value<i32>, Value<i32>)>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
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
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for PH {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_P_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_double_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_double_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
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
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_hash_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_hash_iterator_double__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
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
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_P__std_basic_string_char__std_char_traits_char___std_allocator_char_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_hash_iterator_double__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__int___true_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
