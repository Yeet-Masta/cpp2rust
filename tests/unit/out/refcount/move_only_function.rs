extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_invoke_memfun_ref_0(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Obj>>, i32) -> i32>>>,
    object: LvalueRef<Const<Obj>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.const_cast();
    let args = args.as_pointer();
    return ({ (f.read()).call(LvalueRef::bind((object).clone()), (args.read())) });
}
pub fn __invoke_1(f: LvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = f.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call() });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_2(f: LvalueRef<Quals>) -> i32 {
    let f = f.as_pointer();
    {
        return ({ Quals::operator_call_1(LvalueRef::bind((f).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_3(f: LvalueRef<Const<Quals>>) -> i32 {
    let f = f.const_cast();
    {
        return ({ Quals::operator_call_2(LvalueRef::bind((f).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_4(f: RvalueRef<Quals>) -> i32 {
    let f = f.as_pointer();
    {
        return ({ Quals::operator_call_3(RvalueRef::bind((f).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_5(f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>, args: RvalueRef<i32>) -> i32 {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        return ({ (f.read()).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_6(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ (f.read()).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ (f.read()).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_8(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Obj>>, i32) -> i32>>>,
    args_1: LvalueRef<Const<Obj>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    {
        {
            return ({
                __cpp2rust_invoke_memfun_ref_0(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            });
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(f: LvalueRef<Loud>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ Loud::operator_call(LvalueRef::bind((f).clone()), (args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_10(
    f: LvalueRef<FnPtr<fn(ParameterObject<Vec<i8>>) -> i32>>,
    args: RvalueRef<Vec<i8>>,
) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(
                        args.with_mut(|__v: &mut Vec<i8>| __v.take_chars())
                    ))
                );
                ({ (*f.upgrade().deref()).clone() })
                    .call(ParameterObject::bind(__tmp_0.as_pointer()))
            })
        };
    }
    panic!("ub: non-void function does not return a value")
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
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std___cpp2rust_move_only_callable_int__ {}
impl std_default_delete_std___cpp2rust_move_only_callable_int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<std___cpp2rust_move_only_callable_int_>,
    ) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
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
pub struct std_default_delete_std___cpp2rust_move_only_callable_int__int__ {}
impl std_default_delete_std___cpp2rust_move_only_callable_int__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<std___cpp2rust_move_only_callable_int__int_>,
    ) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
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
pub struct std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ {}
impl std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>,
    ) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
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
pub struct std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____
{}
impl std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn operator_call ( this: LvalueRef<Const<Self>> , mut p : Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.const_cast(); const _: () = assert!(true, "!is_void<T>::value"); ;
;
const _: () = assert!(( 8usize > 0_usize ) , "sizeof(T) > 0"); ;
;
{ let __p = (p ).clone(); if !__p.is_null() { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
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
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ { pub  fn constructor_4_1(this: Ptr<Self>, mut p: Ptr< std___cpp2rust_move_only_callable_int_ > , _a1: LvalueRef<std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ >, _a2: TrueType , ) { let _a1 = _a1.as_pointer(); let _a2 : Value<TrueType >  = Rc::new(RefCell::new(_a2)) ;
field!(this, pointer_).write((p ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std___cpp2rust_move_only_callable_int_>,
}
impl std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_int_ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_move_only_callable_int__ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_move_only_callable_int__ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_move_only_callable_int__ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} pub fn __reset ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_int_ > , ) { let this = this.as_pointer(); let mut old : Ptr< std___cpp2rust_move_only_callable_int_ > = this .with(|__s| __s . pointer_ .clone()) ;
;
;
field!(this , pointer_) .write( (p ).clone() ) ;
if ! ( ( old ).is_null() ) { ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , ) } ) ;
} } }
impl Default for std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ { fn default() -> Self { { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ { pointer_ : Ptr::<std___cpp2rust_move_only_callable_int_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std___cpp2rust_move_only_callable_int__int_>,
}
impl std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_int__int_ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_move_only_callable_int__int__ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_move_only_callable_int__int__ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_move_only_callable_int__int__ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} pub fn __reset ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_int__int_ > , ) { let this = this.as_pointer(); let mut old : Ptr< std___cpp2rust_move_only_callable_int__int_ > = this .with(|__s| __s . pointer_ .clone()) ;
;
;
field!(this , pointer_) .write( (p ).clone() ) ;
if ! ( ( old ).is_null() ) { ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , ) } ) ;
} } pub fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut p : Ptr< std___cpp2rust_move_only_callable_int__int_ > = this .with(|__s| __s . pointer_ .clone()) ;
;
;
field!(this , pointer_) .write( other.with(|__s| __s . pointer_ .clone()) ) ;
field!(other, pointer_) .write( (p ).clone() ) ;
} }
impl Default for std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ { fn default() -> Self { { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ { pointer_ : Ptr::<std___cpp2rust_move_only_callable_int__int_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>,
}
impl std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} pub fn __reset ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ > , ) { let this = this.as_pointer(); let mut old : Ptr< std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ > = this .with(|__s| __s . pointer_ .clone()) ;
;
;
field!(this , pointer_) .write( (p ).clone() ) ;
if ! ( ( old ).is_null() ) { ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , ) } ) ;
} } }
impl Default for std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ { fn default() -> Self { { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ { pointer_ : Ptr::<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { #[offset(0)] #[byte_size(8)] pub pointer_ : Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > , }
impl std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ > = Rc::new(RefCell::new(<std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() )) ;
;
;
std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} pub fn __reset ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.as_pointer(); let mut old : Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > = this .with(|__s| __s . pointer_ .clone()) ;
;
;
field!(this , pointer_) .write( (p ).clone() ) ;
if ! ( ( old ).is_null() ) { ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(this.clone()) , (old ).clone() , ) } ) ;
} } }
impl Default for std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { fn default() -> Self { { std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ { pointer_ : Ptr::<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() , } } } }
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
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
            ({
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return (p).clone();
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ { pub  fn constructor_1_1(this: Ptr<Self>, ) { field!(this, data_).write(<std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_ , }
impl std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ { pub  fn constructor_6(this: Ptr<Self>, other: RvalueRef<std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ >, ) { let other = other.as_pointer(); std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_::constructor_4_1(field_ptr!(this, data_), ( { std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_move_only_callable_int_ > { let this = this.const_cast(); return this .with(|__s| __s . data_ . pointer_ .clone()) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) ;
} pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std___cpp2rust_move_only_callable_int_ > { let this = this.as_pointer(); let mut p : Ptr< std___cpp2rust_move_only_callable_int_ > = this .with(|__s| __s . data_ . pointer_ .clone()) ;
;
;
field!(field!(this , data_), pointer_) .write( Ptr::<std___cpp2rust_move_only_callable_int_>::null() ) ;
return (p ).clone() ;
} pub fn reset ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_int_ > , ) { let this = this.as_pointer(); ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_::__reset ( LvalueRef::bind(field_ptr!(this , data_) ) , (p ).clone() , ) } ) ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<std___cpp2rust_move_only_callable_int_>::null() ) ;
} }
impl std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ { pub  fn constructor_1_1(this: Ptr<Self>, ) { field!(this, data_).write(<std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_ , }
impl std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ { pub fn operator_assign_12 ( this: LvalueRef<Self> , mut _a0 : AnyPtr , ) -> LvalueRef<std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ > { let this = this.as_pointer(); ( { std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::reset ( LvalueRef::bind(this.clone()) , Ptr::<std___cpp2rust_move_only_callable_int__int_>::null() , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_move_only_callable_int__int_ > { let this = this.const_cast(); return this .with(|__s| __s . data_ . pointer_ .clone()) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) ;
} pub fn reset ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_int__int_ > , ) { let this = this.as_pointer(); ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_::__reset ( LvalueRef::bind(field_ptr!(this , data_) ) , (p ).clone() , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_::__swap ( LvalueRef::bind(field_ptr!(this , data_) ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , ) } ) ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__int____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<std___cpp2rust_move_only_callable_int__int_>::null() ) ;
} }
impl std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ { pub  fn constructor_1_1(this: Ptr<Self>, ) { field!(this, data_).write(<std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_ , }
impl std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ { pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ > { let this = this.const_cast(); return this .with(|__s| __s . data_ . pointer_ .clone()) ;
} pub fn reset ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ > , ) { let this = this.as_pointer(); ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_::__reset ( LvalueRef::bind(field_ptr!(this , data_) ) , (p ).clone() , ) } ) ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_int__const_Obj_ref__int__ptr__std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>::null() ) ;
} }
impl std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1_1(this: Ptr<Self>, ) { field!(this, data_).write(<std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_ , }
impl std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.const_cast(); return this .with(|__s| __s . data_ . pointer_ .clone()) ;
} pub fn reset ( this: LvalueRef<Self> , mut p : Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.as_pointer(); ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__reset ( LvalueRef::bind(field_ptr!(this , data_) ) , (p ).clone() , ) } ) ;
} }
impl Destructible for std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ptr__std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char______true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>::null() ) ;
} }
pub fn operator_eq_11(
    p: LvalueRef<Const<std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ >>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::to_bool ( LvalueRef::bind((p ).clone()) , )
    });
}
pub fn operator_eq_12(
    p: LvalueRef<Const<std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ >>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::to_bool ( LvalueRef::bind((p ).clone()) , )
    });
}
pub fn make_unique_13(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc((args.read())),
    );
    return;
}
impl std_move_only_function_int____ {
    pub fn constructor_4_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = f.as_pointer();
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::constructor_1_1(field_ptr!(this, __callable_)) ;
        {}
        ({
            std_move_only_function_int____::__set_1_class__lambda_at_move_only_function_cpp_29_38__class__lambda_at_move_only_function_cpp_29_38_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (f ).clone() ) , )
        });
    }
}
impl std_move_only_function_int____ {
    pub fn constructor_4_2(this: Ptr<Self>, f: RvalueRef<Quals>) {
        let f = f.as_pointer();
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::constructor_1_1(field_ptr!(this, __callable_)) ;
        {}
        ({
            std_move_only_function_int____::__set_1_struct_Quals_struct_Quals(
                LvalueRef::bind(this.clone()),
                RvalueRef::bind((f).clone()),
            )
        });
    }
}
pub fn operator_eq_14(
    f: LvalueRef<Const<std_move_only_function_int____>>,
    mut _a1: AnyPtr,
) -> bool {
    let f = f.const_cast();
    return !({ std_move_only_function_int____::to_bool(LvalueRef::bind((f).clone())) });
}
libcc2rs::shared_static!(
    static __accepts_15: Value<bool> = Rc::new(RefCell::new((!(false)) && (true) && (true)));
);
libcc2rs::shared_static!(
    static __accepts_19: Value<bool> = Rc::new(RefCell::new((!(false)) && (false) && (false)));
);
libcc2rs::shared_static!(
    static __accepts_23: Value<bool> = Rc::new(RefCell::new((!(false)) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_move_only_function_int____ { #[offset(0)] #[byte_size(8)] __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ , }
impl std_move_only_function_int____ {
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<std_move_only_function_int____>) {
        let other = other.as_pointer();
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::constructor_6(field_ptr!(this, __callable_), RvalueRef::bind(field_ptr!(other , __callable_) )) ;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({
            operator_eq_11(
                LvalueRef::bind(field_ptr!(this, __callable_)),
                Ptr::<()>::null().to_any(),
            )
        });
    }
    pub fn operator_call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind(
                ({
                    std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , __callable_) ) , )
                }),
            ))
        });
    }
    fn __set_1_class__lambda_at_move_only_function_cpp_29_38__class__lambda_at_move_only_function_cpp_29_38_(
        this: LvalueRef<Self>,
        init: RvalueRef<FnPtr<fn() -> i32>>,
    ) {
        let this = this.as_pointer();
        let init = init.as_pointer();
        ({
            std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::reset ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ({ let __p = Ptr::alloc(<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_::constructor_1_1(__p.clone(), Tag::new() , RvalueRef::bind((init ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , )
        });
    }
    fn __set_1_struct_Quals_struct_Quals(this: LvalueRef<Self>, init: RvalueRef<Quals>) {
        let this = this.as_pointer();
        let init = init.as_pointer();
        ({
            std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::reset ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ({ let __p = Ptr::alloc(<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_::constructor_1_1(__p.clone(), Tag::new() , RvalueRef::bind((init ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , )
        });
    }
}
impl std_move_only_function_int____const_ {
    pub fn constructor_4_1(this: Ptr<Self>, f: RvalueRef<Quals>) {
        let f = f.as_pointer();
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::constructor_1_1(field_ptr!(this, __callable_)) ;
        {}
        ({
            std_move_only_function_int____const_::__set_1_struct_Quals_struct_Quals(
                LvalueRef::bind(this.clone()),
                RvalueRef::bind((f).clone()),
            )
        });
    }
}
libcc2rs::shared_static!(
    static __accepts_27: Value<bool> = Rc::new(RefCell::new((!(false)) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_move_only_function_int____const_ { #[offset(0)] #[byte_size(8)] __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ , }
impl std_move_only_function_int____const_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ({
            std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind(
                ({
                    std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , __callable_) ) , )
                }),
            ))
        });
    }
    fn __set_1_struct_Quals_struct_Quals(this: LvalueRef<Self>, init: RvalueRef<Quals>) {
        let this = this.as_pointer();
        let init = init.as_pointer();
        ({
            std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::reset ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ({ let __p = Ptr::alloc(<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_::constructor_1_1(__p.clone(), Tag::new() , RvalueRef::bind((init ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , )
        });
    }
}
impl std_move_only_function_int____refref_ {
    pub fn constructor_4_1(this: Ptr<Self>, f: RvalueRef<Quals>) {
        let f = f.as_pointer();
        std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::constructor_1_1(field_ptr!(this, __callable_)) ;
        {}
        ({
            std_move_only_function_int____refref_::__set_1_struct_Quals_struct_Quals(
                LvalueRef::bind(this.clone()),
                RvalueRef::bind((f).clone()),
            )
        });
    }
}
libcc2rs::shared_static!(
    static __accepts_31: Value<bool> = Rc::new(RefCell::new((!(false)) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_move_only_function_int____refref_ { #[offset(0)] #[byte_size(8)] __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ , }
impl std_move_only_function_int____refref_ {
    pub fn operator_call(this: RvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind(
                ({
                    std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , __callable_) ) , )
                }),
            ))
        });
    }
    fn __set_1_struct_Quals_struct_Quals(this: LvalueRef<Self>, init: RvalueRef<Quals>) {
        let this = this.as_pointer();
        let init = init.as_pointer();
        ({
            std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::reset ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ({ let __p = Ptr::alloc(<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_::constructor_1_1(__p.clone(), Tag::new() , RvalueRef::bind((init ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , )
        });
    }
}
impl std_move_only_function_int__int__const_noexcept_ {
    pub fn constructor_4_1(this: Ptr<Self>, f: FnPtr<fn(i32) -> i32>) {
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::constructor_1_1(field_ptr!(this, __callable_)) ;
        {
            if (f).is_null() {
                return;
            }
        }
        ({
            std_move_only_function_int__int__const_noexcept_::__set_1_int__ptr__int__noexcept_int__ref__int__noexcept ( LvalueRef::bind(this.clone()) , (f ).clone() , )
        });
    }
}
libcc2rs::shared_static!(
    static __accepts_34: Value<bool> = Rc::new(RefCell::new((!(false)) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_move_only_function_int__int__const_noexcept_ { #[offset(0)] #[byte_size(8)] __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ , }
impl std_move_only_function_int__int__const_noexcept_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.const_cast();
        return ({
            std___cpp2rust_move_only_callable_int__int_::__call_virtual(
                LvalueRef::bind(
                    ({
                        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , __callable_) ) , )
                    }),
                ),
                args,
            )
        });
    }
    fn __set_1_int__ptr__int__noexcept_int__ref__int__noexcept(
        this: LvalueRef<Self>,
        init: FnPtr<fn(i32) -> i32>,
    ) {
        let this = this.as_pointer();
        ({
            std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::reset ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ({ let __p = Ptr::alloc(<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_::constructor_1_1(__p.clone(), Tag::new() , (init ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , )
        });
    }
}
impl std_move_only_function_int__int__ {
    pub fn constructor_4_1(this: Ptr<Self>, f: LvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::constructor_1_1(field_ptr!(this, __callable_)) ;
        {
            if (f.read()).is_null() {
                return;
            }
        }
        ({
            std_move_only_function_int__int__::__set_1_int__ptr__int__int__ptrref__int_(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((f).clone()),
            )
        });
    }
}
impl std_move_only_function_int__int__ {
    pub fn constructor_4_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let f = f.as_pointer();
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::constructor_1_1(field_ptr!(this, __callable_)) ;
        {
            if (f.read()).is_null() {
                return;
            }
        }
        ({
            std_move_only_function_int__int__::__set_1_int__ptr__int__noexcept_int__ptr__int__noexcept ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (f ).clone() ) , )
        });
    }
}
impl std_move_only_function_int__int__ {
    pub fn constructor_5_3(this: Ptr<Self>, _a0: Tag<Loud>) {
        let _a0: Value<Tag<Loud>> = Rc::new(RefCell::new(_a0));
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::constructor_1_1(field_ptr!(this, __callable_)) ;
        ({ std_move_only_function_int__int__::__set_1_struct_Loud(LvalueRef::bind(this.clone())) });
    }
}
libcc2rs::shared_static!(
    static __accepts_38: Value<bool> = Rc::new(RefCell::new((!(false)) && (true) && (true)));
);
libcc2rs::shared_static!(
    static __accepts_42: Value<bool> = Rc::new(RefCell::new((!(false)) && (true) && (true)));
);
libcc2rs::shared_static!(
    static __accepts_46: Value<bool> = Rc::new(RefCell::new((!(false)) && (false) && (false)));
);
libcc2rs::shared_static!(
    static __accepts_50: Value<bool> = Rc::new(RefCell::new((!(false)) && (false) && (false)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_move_only_function_int__int__ { #[offset(0)] #[byte_size(8)] __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ , }
impl std_move_only_function_int__int__ {
    pub fn operator_assign_8(
        this: LvalueRef<Self>,
        mut _a0: AnyPtr,
    ) -> LvalueRef<std_move_only_function_int__int__> {
        let this = this.as_pointer();
        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ :: operator_assign_12 ( LvalueRef::bind(field_ptr!(this , __callable_) ) , Ptr::<()>::null().to_any() , ) ;
        return LvalueRef::bind((this).clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !({
            operator_eq_12(
                LvalueRef::bind(field_ptr!(this, __callable_)),
                Ptr::<()>::null().to_any(),
            )
        });
    }
    pub fn operator_call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        return ({
            std___cpp2rust_move_only_callable_int__int_::__call_virtual(
                LvalueRef::bind(
                    ({
                        std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , __callable_) ) , )
                    }),
                ),
                args,
            )
        });
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_move_only_function_int__int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::swap ( LvalueRef::bind(field_ptr!(this , __callable_) ) , LvalueRef ::bind ( field_ptr!(other , __callable_) ) , )
        });
    }
    fn __set_1_int__ptr__int__int__ptrref__int_(
        this: LvalueRef<Self>,
        init: LvalueRef<FnPtr<fn(i32) -> i32>>,
    ) {
        let this = this.as_pointer();
        let init = init.as_pointer();
        ({
            std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::reset ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ({ let __p = Ptr::alloc(<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_::constructor_1_1(__p.clone(), Tag::new() , LvalueRef::bind((init ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , )
        });
    }
    fn __set_1_int__ptr__int__noexcept_int__ptr__int__noexcept(
        this: LvalueRef<Self>,
        init: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) {
        let this = this.as_pointer();
        let init = init.as_pointer();
        ({
            std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::reset ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ({ let __p = Ptr::alloc(<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_::constructor_1_1(__p.clone(), Tag::new() , RvalueRef::bind((init ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , )
        });
    }
    fn __set_1_struct_Loud(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::reset ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ({ let __p = Ptr::alloc(<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_::constructor_1_1(__p.clone(), Tag::new() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , )
        });
    }
    pub fn operator_assign_9_int__ptr__int__noexcept(
        this: LvalueRef<Self>,
        f: RvalueRef<FnPtr<fn(i32) -> i32>>,
    ) -> LvalueRef<std_move_only_function_int__int__> {
        let this = this.as_pointer();
        let f = f.as_pointer();
        {
            temporary!(__tmp_1: Value<std_move_only_function_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_move_only_function_int__int__::swap(
                    LvalueRef::bind(temporary!(
                        __tmp_1,
                        std_move_only_function_int__int__::constructor_4_2(
                            __tmp_1.as_pointer(),
                            RvalueRef::bind((f).clone())
                        )
                    )),
                    LvalueRef::bind((this).clone()),
                )
            })
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_move_only_function_int__const_Obj_ref__int__ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Obj>>, i32) -> i32>>>,
    ) {
        let f = f.as_pointer();
        std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___::constructor_1_1(field_ptr!(this, __callable_)) ;
        {
            if (f.read()).is_null() {
                return;
            }
        }
        ({
            std_move_only_function_int__const_Obj_ref__int__::__set_1_int__Obj_ptr__int__const_int__Obj_ptr__int__const ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (f ).clone() ) , )
        });
    }
}
libcc2rs::shared_static!(
    static __accepts_54: Value<bool> = Rc::new(RefCell::new((!(false)) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_move_only_function_int__const_Obj_ref__int__ { #[offset(0)] #[byte_size(8)] __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ , }
impl std_move_only_function_int__const_Obj_ref__int__ {
    pub fn operator_call(
        this: LvalueRef<Self>,
        args_0: LvalueRef<Const<Obj>>,
        mut args_1: i32,
    ) -> i32 {
        let this = this.as_pointer();
        let args_0 = args_0.const_cast();
        return ({
            std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::__call_virtual(
                LvalueRef::bind(
                    ({
                        std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , __callable_) ) , )
                    }),
                ),
                LvalueRef::bind((args_0).clone()),
                args_1,
            )
        });
    }
    fn __set_1_int__Obj_ptr__int__const_int__Obj_ptr__int__const(
        this: LvalueRef<Self>,
        init: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Obj>>, i32) -> i32>>>,
    ) {
        let this = this.as_pointer();
        let init = init.as_pointer();
        ({
            std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___::reset ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ({ let __p = Ptr::alloc(<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_::constructor_1_1(__p.clone(), Tag::new() , RvalueRef::bind((init ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , )
        });
    }
}
impl std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_4_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(ParameterObject<Vec<i8> >,) -> i32 > >, ) { let f = f.as_pointer(); std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1_1(field_ptr!(this, __callable_)) ;
;
;
{ } ( { std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____::__set_1_class__lambda_at_move_only_function_cpp_54_50__class__lambda_at_move_only_function_cpp_54_50_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (f ).clone() ) , ) } ) ;
} }
libcc2rs::shared_static!(
    static __accepts_58: Value<bool> = Rc::new(RefCell::new((!(false)) && (true) && (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(8)]
pub struct std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ { #[offset(0)] #[byte_size(8)] __callable_ : std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ , }
impl std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn operator_call ( this: LvalueRef<Self> , args : ParameterObject<Vec<i8> > , ) { let args = args.as_pointer(); let this = this.as_pointer(); { temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { let __object = ( { std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_arrow ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ) } ) ; temporary!(__tmp_2 = Rc::new(RefCell::new(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ))); std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__call_virtual ( LvalueRef::bind(__object) , ParameterObject::bind(__tmp_2.as_pointer()) , ) } ) } ;
return ;
;
} fn __set_1_class__lambda_at_move_only_function_cpp_54_50__class__lambda_at_move_only_function_cpp_54_50_ ( this: LvalueRef<Self> , init: RvalueRef<FnPtr<fn(ParameterObject<Vec<i8> >,) -> i32 > >, ) { let this = this.as_pointer(); let init = init.as_pointer(); ( { std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____::reset ( LvalueRef::bind(field_ptr!(this , __callable_) ) , ({ let __p = Ptr::alloc(<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p.clone(), Tag::new() , RvalueRef::bind((init ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
} }
libcc2rs::shared_static!(
    pub static __cpp2rust_is_empty_callable_62: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_is_empty_callable_63: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_is_empty_callable_64: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_is_empty_callable_65: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_is_empty_callable_66: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __cpp2rust_is_empty_callable_67: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_move_only_callable_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_move_only_callable_int__VTable>,
}
pub struct std___cpp2rust_move_only_callable_int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_move_only_callable_int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_move_only_callable_int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_move_only_callable_int_>),
    pub __call: fn(LvalueRef<std___cpp2rust_move_only_callable_int_>) -> i32,
}
impl std___cpp2rust_move_only_callable_int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__VTable =
        std___cpp2rust_move_only_callable_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_int_>(
                c"St29__cpp2rust_move_only_callableIiJEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            __call: |__this| pure_virtual_call(),
        };
    pub fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_int_>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().__call;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_move_only_callable_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_move_only_callable_int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_move_only_callable_int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_move_only_callable_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int_::__VTABLE_0,
        ));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_move_only_callable_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_move_only_callable_int__int__VTable>,
}
pub struct std___cpp2rust_move_only_callable_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_move_only_callable_int__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_move_only_callable_int__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_move_only_callable_int__int_>),
    pub __call: fn(LvalueRef<std___cpp2rust_move_only_callable_int__int_>, i32) -> i32,
}
impl std___cpp2rust_move_only_callable_int__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__int__VTable =
        std___cpp2rust_move_only_callable_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_int__int_>(
                c"St29__cpp2rust_move_only_callableIiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__int_>()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            __call: |__this, __a0| pure_virtual_call(),
        };
    pub fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_int__int_>,
        __a0: i32,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().__call;
        __f(this, __a0)
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_int__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_move_only_callable_int__int_>,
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
impl std___cpp2rust_move_only_callable_int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_move_only_callable_int__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_int__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_move_only_callable_int__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__int_::__VTABLE_0,
        ));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable>,
}
pub struct std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>),
    pub __call: fn(
        LvalueRef<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>,
        LvalueRef<Const<Obj>>,
        i32,
    ) -> i32,
}
impl std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable =
        std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>(
                c"St29__cpp2rust_move_only_callableIiJRK3ObjiEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_move_only_callable_int__const_Obj_ref__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            __call: |__this, __a0, __a1| pure_virtual_call(),
        };
    pub fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>,
        __a0: LvalueRef<Const<Obj>>,
        __a1: i32,
    ) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().__call;
        __f(this, __a0, __a1)
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>,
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
impl std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::__VTABLE_0,
        ));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] pub __vptr: VPtr<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable>, }
pub struct std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable { pub __type: TypeInfo, pub __cast:  fn(Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>, pub __delete:  fn(Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ), pub __destroy:  fn(Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ), pub __call:  fn(LvalueRef<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>, ParameterObject<Vec<i8> >) , }
impl std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { const __VTABLE_0: std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable = std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St29__cpp2rust_move_only_callableIvJNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type|  { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new(__p.clone())); } None },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),__call: |__this, __a0,| pure_virtual_call(),}; pub  fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>, __a0: ParameterObject<Vec<i8> >,) { let __f = this.as_pointer().with(|__s| __s.__vptr).get().__call; __f(this, __a0,) } }
impl Polymorphic for std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>) { let __p = this.as_pointer(); let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); field!(this, __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); } }
impl Destructible for std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this, __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); }  fn delete_object(this: Ptr<Self>) { Self::delete_virtual(this) } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ { pub  fn constructor_1_1(this: Ptr<Self>, _a0: Tag<()> , init: RvalueRef<FnPtr<fn() -> i32 > >, ) { let init = init.as_pointer(); let _a0 : Value<Tag<()> >  = Rc::new(RefCell::new(_a0)) ;
std___cpp2rust_move_only_callable_int_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_::__VTABLE_0)); field!(this, __f).write((*init.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_move_only_callable_int_,
    #[offset(8)]
    #[byte_size(8)]
    pub __f: FnPtr<fn() -> i32>,
}
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ { const __VTABLE_0: std___cpp2rust_move_only_callable_int__VTable = std___cpp2rust_move_only_callable_int__VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>(c"St32__cpp2rust_move_only_callable_ofIZ4mainE3$_0RS0_iJEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },__call: |__this, |  { std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_::__call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_, __base))), ) },}; pub  fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>, )  -> i32 { std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_move_only_callable_int_> for std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ {  fn upcast(__p: Ptr< std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ > ) -> Ptr< std___cpp2rust_move_only_callable_int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_> for std___cpp2rust_move_only_callable_int_ {  fn downcast(__p: Ptr< std___cpp2rust_move_only_callable_int_ > ) -> Ptr< std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_, __base))) } }
impl Polymorphic for std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ { pub fn __call ( this: LvalueRef<Self> , ) -> i32 { let this = this.as_pointer(); { return ( { invoke_68 ( LvalueRef ::bind ( field_ptr!(this , __f) ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_move_only_callable_int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_29_38____lambda_at_move_only_function_cpp_29_38__ref__int_::__VTABLE_0)); field!(this, __f).write((*_a0.upgrade().deref()) . __f .move_from() ); } }
impl std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: Tag<()>, init: RvalueRef<Quals>) {
        let init = init.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        std___cpp2rust_move_only_callable_int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_::__VTABLE_0,
        ));
        field!(this, __f).write((*init.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_move_only_callable_int_,
    #[offset(8)]
    #[byte_size(1)]
    pub __f: Quals,
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__VTable =
        std___cpp2rust_move_only_callable_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>(
                c"St32__cpp2rust_move_only_callable_ofI5QualsRS0_iJEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>(
                        offset_of_field!(
                            std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>(
                        offset_of_field!(
                            std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>(
                        offset_of_field!(
                            std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            __call: |__this| {
                std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_::__call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_, __base))), )
            },
        };
    pub fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>,
    ) -> i32 {
        std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_move_only_callable_int_>
    for std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>,
    ) -> Ptr<std___cpp2rust_move_only_callable_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>
    for std___cpp2rust_move_only_callable_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_move_only_callable_int_>,
    ) -> Ptr<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>(
                offset_of_field!(
                    std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>,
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
impl std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_ {
    pub fn __call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            return ({ invoke_69(LvalueRef::bind(field_ptr!(this, __f))) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_move_only_callable_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_::__VTABLE_0,
        ));
        field!(this, __f).write(_a0.with(|__s| __s.__f));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_move_only_callable_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_ref__int_::__VTABLE_0,
        ));
        field!(this, __f).write({ (*_a0.upgrade().deref()).__f });
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: Tag<()>, init: RvalueRef<Quals>) {
        let init = init.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        std___cpp2rust_move_only_callable_int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_::__VTABLE_0,
        ));
        field!(this, __f).write((*init.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_move_only_callable_int_,
    #[offset(8)]
    #[byte_size(1)]
    pub __f: Quals,
}
impl std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__VTable =
        std___cpp2rust_move_only_callable_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>(
                c"St32__cpp2rust_move_only_callable_ofI5QualsRKS0_iJEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            __call: |__this| {
                std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_::__call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_, __base))), )
            },
        };
    pub fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>,
    ) -> i32 {
        std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_move_only_callable_int_>
    for std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>,
    ) -> Ptr<std___cpp2rust_move_only_callable_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>
    for std___cpp2rust_move_only_callable_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_move_only_callable_int_>,
    ) -> Ptr<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>(
                offset_of_field!(
                    std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>,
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
impl std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_ {
    pub fn __call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            return ({ invoke_70(LvalueRef::bind(field_ptr!(this, __f))) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_move_only_callable_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_::__VTABLE_0,
        ));
        field!(this, __f).write(_a0.with(|__s| __s.__f));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_move_only_callable_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__const_Quals_ref__int_::__VTABLE_0,
        ));
        field!(this, __f).write({ (*_a0.upgrade().deref()).__f });
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: Tag<()>, init: RvalueRef<Quals>) {
        let init = init.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        std___cpp2rust_move_only_callable_int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_::__VTABLE_0,
        ));
        field!(this, __f).write((*init.upgrade().deref()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_move_only_callable_int_,
    #[offset(8)]
    #[byte_size(1)]
    pub __f: Quals,
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__VTable =
        std___cpp2rust_move_only_callable_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>(
                c"St32__cpp2rust_move_only_callable_ofI5QualsOS0_iJEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>(
                        offset_of_field!(
                            std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int_>() {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>(
                        offset_of_field!(
                            std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>(
                        offset_of_field!(
                            std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            __call: |__this| {
                std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_::__call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_, __base))), )
            },
        };
    pub fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>,
    ) -> i32 {
        std___cpp2rust_move_only_callable_int_::__call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_move_only_callable_int_>
    for std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>,
    ) -> Ptr<std___cpp2rust_move_only_callable_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>
    for std___cpp2rust_move_only_callable_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_move_only_callable_int_>,
    ) -> Ptr<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>(
                offset_of_field!(
                    std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>,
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
impl std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_ {
    pub fn __call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            return ({ invoke_71(RvalueRef::bind(field_ptr!(this, __f))) });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_move_only_callable_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_::__VTABLE_0,
        ));
        field!(this, __f).write(_a0.with(|__s| __s.__f));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_move_only_callable_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Quals__Quals_refref__int_::__VTABLE_0,
        ));
        field!(this, __f).write({ (*_a0.upgrade().deref()).__f });
    }
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ { pub  fn constructor_1_1(this: Ptr<Self>, _a0: Tag<()> , init: FnPtr<fn(i32 ,) -> i32 > , ) { let _a0 : Value<Tag<()> >  = Rc::new(RefCell::new(_a0)) ;
std___cpp2rust_move_only_callable_int__int_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_::__VTABLE_0)); field!(this, __f).write((init ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_move_only_callable_int__int_,
    #[offset(8)]
    #[byte_size(8)]
    pub __f: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ { const __VTABLE_0: std___cpp2rust_move_only_callable_int__int__VTable = std___cpp2rust_move_only_callable_int__int__VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>(c"St32__cpp2rust_move_only_callable_ofIPDoFiiERKS1_iJiEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },__call: |__this, __a0,|  { std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_::__call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_, __base))), __a0,) },}; pub  fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>, __a0: i32 ,)  -> i32 { std___cpp2rust_move_only_callable_int__int_::__call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } }
impl Upcast<std___cpp2rust_move_only_callable_int__int_> for std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ {  fn upcast(__p: Ptr< std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ > ) -> Ptr< std___cpp2rust_move_only_callable_int__int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_> for std___cpp2rust_move_only_callable_int__int_ {  fn downcast(__p: Ptr< std___cpp2rust_move_only_callable_int__int_ > ) -> Ptr< std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_, __base))) } }
impl Polymorphic for std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ { pub fn __call ( this: LvalueRef<Self> , args : i32 , ) -> i32 { let this = this.as_pointer(); let args : Value<i32 >  = Rc::new(RefCell::new(args)) ;
{ return ( { invoke_72 ( LvalueRef ::bind ( field_ptr!(this , __f) ) , RvalueRef ::bind ( args .as_pointer() ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_move_only_callable_int__int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_::__VTABLE_0)); field!(this, __f).write(_a0.with(|__s| __s . __f .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_move_only_callable_int__int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrconst_ref__int__noexcept__int__int_::__VTABLE_0)); field!(this, __f).write({ (*_a0.upgrade().deref()) . __f .clone() } ); } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: Tag<()>, init: LvalueRef<FnPtr<fn(i32) -> i32>>) {
        let init = init.as_pointer();
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        std___cpp2rust_move_only_callable_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_::__VTABLE_0));
        field!(this, __f).write((init.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_move_only_callable_int__int_,
    #[offset(8)]
    #[byte_size(8)]
    pub __f: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__int__VTable =
        std___cpp2rust_move_only_callable_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
            >(c"St32__cpp2rust_move_only_callable_ofIPFiiERS1_iJiEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>() { return Some(Box::new(__p.clone())); }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__int_>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            __call: |__this, __a0| {
                std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_::__call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_, __base))), __a0,)
            },
        };
    pub fn __call_virtual(
        this: LvalueRef<
            std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
        >,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_move_only_callable_int__int_::__call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std___cpp2rust_move_only_callable_int__int_>
    for std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>,
    ) -> Ptr<std___cpp2rust_move_only_callable_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>
    for std___cpp2rust_move_only_callable_int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_move_only_callable_int__int_>,
    ) -> Ptr<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>,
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
impl std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_ {
    pub fn __call(this: LvalueRef<Self>, args: i32) -> i32 {
        let this = this.as_pointer();
        let args: Value<i32> = Rc::new(RefCell::new(args));
        {
            return ({
                invoke_73(
                    LvalueRef::bind(field_ptr!(this, __f)),
                    RvalueRef::bind(args.as_pointer()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<
                std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
            >,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_move_only_callable_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_::__VTABLE_0));
        field!(this, __f).write(_a0.with(|__s| __s.__f.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_move_only_callable_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int___int__ptrref__int___int__int_::__VTABLE_0));
        field!(this, __f).write({ (*_a0.upgrade().deref()).__f.clone() });
    }
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ { pub  fn constructor_1_1(this: Ptr<Self>, _a0: Tag<()> , init: RvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) { let init = init.as_pointer(); let _a0 : Value<Tag<()> >  = Rc::new(RefCell::new(_a0)) ;
std___cpp2rust_move_only_callable_int__int_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_::__VTABLE_0)); field!(this, __f).write((init.read()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_move_only_callable_int__int_,
    #[offset(8)]
    #[byte_size(8)]
    pub __f: FnPtr<fn(i32) -> i32>,
}
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ { const __VTABLE_0: std___cpp2rust_move_only_callable_int__int__VTable = std___cpp2rust_move_only_callable_int__int__VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>(c"St32__cpp2rust_move_only_callable_ofIPDoFiiERS1_iJiEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },__call: |__this, __a0,|  { std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_::__call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_, __base))), __a0,) },}; pub  fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>, __a0: i32 ,)  -> i32 { std___cpp2rust_move_only_callable_int__int_::__call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } }
impl Upcast<std___cpp2rust_move_only_callable_int__int_> for std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ {  fn upcast(__p: Ptr< std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ > ) -> Ptr< std___cpp2rust_move_only_callable_int__int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_> for std___cpp2rust_move_only_callable_int__int_ {  fn downcast(__p: Ptr< std___cpp2rust_move_only_callable_int__int_ > ) -> Ptr< std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_, __base))) } }
impl Polymorphic for std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ { pub fn __call ( this: LvalueRef<Self> , args : i32 , ) -> i32 { let this = this.as_pointer(); let args : Value<i32 >  = Rc::new(RefCell::new(args)) ;
{ return ( { invoke_74 ( LvalueRef ::bind ( field_ptr!(this , __f) ) , RvalueRef ::bind ( args .as_pointer() ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_move_only_callable_int__int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_::__VTABLE_0)); field!(this, __f).write(_a0.with(|__s| __s . __f .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_move_only_callable_int__int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__ptr__int__noexcept__int__ptrref__int__noexcept__int__int_::__VTABLE_0)); field!(this, __f).write({ (*_a0.upgrade().deref()) . __f .clone() } ); } }
impl std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ { pub  fn constructor_1_1(this: Ptr<Self>, _a0: Tag<()> , init: RvalueRef<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<Obj >>,i32 ,) -> i32 > > >, ) { let init = init.as_pointer(); let _a0 : Value<Tag<()> >  = Rc::new(RefCell::new(_a0)) ;
std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_::__VTABLE_0)); field!(this, __f).write((init.read()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_move_only_callable_int__const_Obj_ref__int_,
    #[offset(8)]
    #[byte_size(16)]
    pub __f: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Obj>>, i32) -> i32>>,
}
impl std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ { const __VTABLE_0: std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable = std___cpp2rust_move_only_callable_int__const_Obj_ref__int__VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>(c"St32__cpp2rust_move_only_callable_ofIM3ObjKFiiERS2_iJRKS0_iEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },__call: |__this, __a0,__a1,|  { std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_::__call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_, __base))), __a0,__a1,) },}; pub  fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>, __a0: LvalueRef<Const<Obj >>,__a1: i32 ,)  -> i32 { std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::__call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,__a1,) } }
impl Upcast<std___cpp2rust_move_only_callable_int__const_Obj_ref__int_> for std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ {  fn upcast(__p: Ptr< std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ > ) -> Ptr< std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_> for std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ {  fn downcast(__p: Ptr< std___cpp2rust_move_only_callable_int__const_Obj_ref__int_ > ) -> Ptr< std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_, __base))) } }
impl Polymorphic for std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ { pub fn __call ( this: LvalueRef<Self> , args_0: LvalueRef<Const<Obj >>, args_1 : i32 , ) -> i32 { let this = this.as_pointer(); let args_0 = args_0.const_cast(); let args_1 : Value<i32 >  = Rc::new(RefCell::new(args_1)) ;
{ return ( { invoke_75 ( LvalueRef ::bind ( field_ptr!(this , __f) ) , LvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( args_1 .as_pointer() ) , ) } ) ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_::__VTABLE_0)); field!(this, __f).write(_a0.with(|__s| __s . __f .clone()) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_move_only_callable_int__const_Obj_ref__int_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of_int__Obj_ptr__int__const__int__Obj_ptrref__int__const__int__const_Obj_ref__int_::__VTABLE_0)); field!(this, __f).write({ (*_a0.upgrade().deref()) . __f .clone() } ); } }
impl std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, _a0: Tag<()>) {
        let _a0: Value<Tag<()>> = Rc::new(RefCell::new(_a0));
        std___cpp2rust_move_only_callable_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_::__VTABLE_0,
        ));
        field!(this, __f).write(<Loud>::default());
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_move_only_callable_int__int_,
    #[offset(8)]
    #[byte_size(1)]
    pub __f: Loud,
}
impl std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    const __VTABLE_0: std___cpp2rust_move_only_callable_int__int__VTable =
        std___cpp2rust_move_only_callable_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>(
                c"St32__cpp2rust_move_only_callable_ofI4LoudRS0_iJiEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>(
                        offset_of_field!(
                            std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_int__int_>()
                {
                    return Some(Box::new(
                        (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                    ));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>(
                        offset_of_field!(
                            std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>(
                        offset_of_field!(
                            std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            __call: |__this, __a0| {
                std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_::__call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>(offset_of_field!(std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_, __base))), __a0,)
            },
        };
    pub fn __call_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_move_only_callable_int__int_::__call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
}
impl Upcast<std___cpp2rust_move_only_callable_int__int_>
    for std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>,
    ) -> Ptr<std___cpp2rust_move_only_callable_int__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>
    for std___cpp2rust_move_only_callable_int__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_move_only_callable_int__int_>,
    ) -> Ptr<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>(
                offset_of_field!(
                    std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_,
                    __base
                ),
            )
        })
    }
}
impl Polymorphic for std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>,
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
impl std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_ {
    pub fn __call(this: LvalueRef<Self>, args: i32) -> i32 {
        let this = this.as_pointer();
        let args: Value<i32> = Rc::new(RefCell::new(args));
        {
            return ({
                invoke_76(
                    LvalueRef::bind(field_ptr!(this, __f)),
                    RvalueRef::bind(args.as_pointer()),
                )
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_move_only_callable_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_move_only_callable_of_Loud__Loud_ref__int__int_::__VTABLE_0,
        ));
        Loud::constructor_2(field_ptr!(this, __f), RvalueRef::bind(field_ptr!(_a0, __f)));
    }
}
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub  fn constructor_1_1(this: Ptr<Self>, _a0: Tag<()> , init: RvalueRef<FnPtr<fn(ParameterObject<Vec<i8> >,) -> i32 > >, ) { let init = init.as_pointer(); let _a0 : Value<Tag<()> >  = Rc::new(RefCell::new(_a0)) ;
std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); field!(this, __f).write((*init.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(8)] #[byte_size(1)] pub __f : FnPtr<fn(ParameterObject<Vec<i8> >,) -> i32 > , }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { const __VTABLE_0: std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable = std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char____VTable {__type: TypeInfo::of::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>(c"St32__cpp2rust_move_only_callable_ofIZ4mainE3$_0RS0_vJNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },__call: |__this, __a0,|  { std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))), __a0,) },}; pub  fn __call_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>, __a0: ParameterObject<Vec<i8> >,) { std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } }
impl Upcast<std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn upcast(__p: Ptr< std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn downcast(__p: Ptr< std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr< std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl Polymorphic for std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn delete_virtual(__p: Ptr< std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub fn __call ( this: LvalueRef<Self> , args : ParameterObject<Vec<i8> > , ) { let args = args.as_pointer(); let this = this.as_pointer(); { ( { invoke_77 ( LvalueRef ::bind ( field_ptr!(this , __f) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} } pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); field!(this, __f).write((*_a0.upgrade().deref()) . __f .copy_from() ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_move_only_callable_of__lambda_at_move_only_function_cpp_54_50____lambda_at_move_only_function_cpp_54_50__ref__void__std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0)); field!(this, __f).write((*_a0.upgrade().deref()) . __f .move_from() ); } }
pub type Color = u8;
pub const Color_Red: Color = 3;
pub type Plain = i32;
pub const Plain_P: Plain = -2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Quals {}
impl Quals {
    pub fn operator_call_1(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 1;
    }
    pub fn operator_call_2(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 2;
    }
    pub fn operator_call_3(this: RvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return 3;
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(1)]
pub struct Loud {}
impl Loud {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: RvalueRef<Loud>) {
        let _a0 = _a0.as_pointer();
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.const_cast();
        return x;
    }
}
impl Destructible for Loud {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"~")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        };
    }
}
impl Default for Loud {
    fn default() -> Self {
        { Loud {} }
    }
}
pub fn twice_78(mut x: i32) -> i32 {
    return (2 * x);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Obj {
    #[offset(0)]
    pub v: i32,
}
impl Obj {
    pub fn get(this: LvalueRef<Const<Self>>, mut d: i32) -> i32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.v) + d);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(f, (std_move_only_function_int____), |f| {
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<FnPtr<fn() -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_move_only_function_int____::constructor_4_1(
            f.clone(),
            RvalueRef::bind(temporary!(
                __tmp_3 = Rc::new(RefCell::new(lambda!(
                    {
                        #[move_constructor(
                            std_unique_ptr_int__std_default_delete_int__::constructor_6
                        )]
                        let p: Value<
                            std_unique_ptr_int__std_default_delete_int__,
                        > = Rc::new(RefCell::new({
                            let __v: Value<std_unique_ptr_int__std_default_delete_int__> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            ({
                                temporary!(__tmp_4 = Rc::new(RefCell::new(8)));
                                make_unique_13(
                                    __v.as_pointer(),
                                    RvalueRef::bind(__tmp_4.as_pointer()),
                                )
                            });
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }));
                    },
                    || -> i32 {
                        return ({
                            std_unique_ptr_int__std_default_delete_int__::operator_deref(
                                LvalueRef::bind(p.as_pointer()),
                            )
                        })
                        .as_pointer()
                        .with_mut(|__v| __v.prefix_inc().clone());
                    }
                )))
            )),
        )
    });
    {
        match (
            {
                let mut __tmp_6 = {
                    ({
                        std_move_only_function_int____::operator_call(LvalueRef::bind(
                            f.as_pointer(),
                        ))
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
                libcc2rs::cout()
            },
            {
                ({ std_move_only_function_int____::operator_call(LvalueRef::bind(f.as_pointer())) })
            },
        ) {
            (__tmp_5, mut __tmp_7) => {
                __tmp_5.with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(
        g,
        std_move_only_function_int____::constructor_3(RvalueRef::bind(f.as_pointer()))
    );
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_11 = {
                            ({
                                std_move_only_function_int____::to_bool(LvalueRef::bind(
                                    f.as_pointer(),
                                ))
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_11)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std_move_only_function_int____::to_bool(LvalueRef::bind(g.as_pointer()))
                        })
                    },
                ) {
                    (__tmp_10, mut __tmp_12) => {
                        __tmp_10.with_mut(|__v: &mut Stream| __v.put((__tmp_12)));
                        (__tmp_10).clone()
                    }
                },
                {
                    ({
                        operator_eq_14(LvalueRef::bind(f.as_pointer()), Ptr::<()>::null().to_any())
                    })
                },
            ) {
                (__tmp_9, mut __tmp_13) => {
                    __tmp_9.with_mut(|__v: &mut Stream| __v.put((__tmp_13)));
                    (__tmp_9).clone()
                }
            },
            {
                (!({ operator_eq_14(LvalueRef::bind(g.as_pointer()), Ptr::<()>::null().to_any()) }))
            },
        ) {
            (__tmp_8, mut __tmp_14) => {
                __tmp_8.with_mut(|__v: &mut Stream| __v.put((__tmp_14)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        temporary!(__tmp_19: Value<Quals > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<std_move_only_function_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<Quals > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<std_move_only_function_int____const_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<Quals > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<std_move_only_function_int____refref_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_17 = {
                            ({
                                std_move_only_function_int____::operator_call(LvalueRef::bind(
                                    temporary!(
                                        __tmp_18,
                                        std_move_only_function_int____::constructor_4_2(
                                            __tmp_18.as_pointer(),
                                            RvalueRef::bind(temporary!(
                                                __tmp_19 =
                                                    Rc::new(RefCell::new(<Quals>::default()))
                                            ))
                                        )
                                    ),
                                ))
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_17)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            std_move_only_function_int____const_::operator_call(LvalueRef::bind(
                                temporary!(
                                    __tmp_21,
                                    std_move_only_function_int____const_::constructor_4_1(
                                        __tmp_21.as_pointer(),
                                        RvalueRef::bind(temporary!(
                                            __tmp_22 = Rc::new(RefCell::new(<Quals>::default()))
                                        ))
                                    )
                                ),
                            ))
                        })
                    },
                ) {
                    (__tmp_16, mut __tmp_20) => {
                        __tmp_16.with_mut(|__v: &mut Stream| __v.put((__tmp_20)));
                        (__tmp_16).clone()
                    }
                },
                {
                    ({
                        std_move_only_function_int____refref_::operator_call(RvalueRef::bind(
                            temporary!(
                                __tmp_24,
                                std_move_only_function_int____refref_::constructor_4_1(
                                    __tmp_24.as_pointer(),
                                    RvalueRef::bind(temporary!(
                                        __tmp_25 = Rc::new(RefCell::new(<Quals>::default()))
                                    ))
                                )
                            ),
                        ))
                    })
                },
            ) {
                (__tmp_15, mut __tmp_23) => {
                    __tmp_15.with_mut(|__v: &mut Stream| __v.put((__tmp_23)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(
        h,
        std_move_only_function_int__int__const_noexcept_::constructor_4_1(
            FnPtr::<fn(i32) -> i32>::new(twice_78)
        )
    );
    {
        {
            let mut __tmp_26 = {
                ({
                    std_move_only_function_int__int__const_noexcept_::operator_call(
                        LvalueRef::bind(h.as_pointer()),
                        4,
                    )
                })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_26)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let none: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::null()));
    object!(
        n,
        std_move_only_function_int__int__::constructor_4_1(LvalueRef::bind(none.as_pointer()))
    );
    {
        {
            let mut __tmp_27 = {
                !({ std_move_only_function_int__int__::to_bool(LvalueRef::bind(n.as_pointer())) })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_27)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        temporary!(__tmp_28: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_28 = Rc::new(RefCell::new((FnPtr::<fn(i32) -> i32>::new(twice_78)))));
            std_move_only_function_int__int__::operator_assign_9_int__ptr__int__noexcept(
                LvalueRef::bind(n.as_pointer()),
                RvalueRef::bind(__tmp_28.as_pointer()),
            )
        })
    };
    {
        {
            let mut __tmp_29 = {
                ({
                    std_move_only_function_int__int__::operator_call(
                        LvalueRef::bind(n.as_pointer()),
                        5,
                    )
                })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_29)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(m, (std_move_only_function_int__const_Obj_ref__int__), |m| {
        temporary!(__tmp_30: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<Const<Obj >>,i32 ,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_move_only_function_int__const_Obj_ref__int__::constructor_4_1(
            m.clone(),
            RvalueRef::bind(temporary!(
                __tmp_30 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                    fn(LvalueRef<Const<Obj>>, i32) -> i32,
                >::new(
                    Obj::get
                ))))
            )),
        )
    });
    {
        temporary!(__tmp_32: Value<Obj > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_31 = {
                    ({
                        temporary!(__tmp_32 = Rc::new(RefCell::new(Obj { v: 4 })));
                        std_move_only_function_int__const_Obj_ref__int__::operator_call(
                            LvalueRef::bind(m.as_pointer()),
                            LvalueRef::bind(__tmp_32.as_pointer()),
                            3,
                        )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_31)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    {
        object!(
            l,
            std_move_only_function_int__int__::constructor_5_3(Tag::new())
        );
        {
            let mut __tmp_33 = {
                ({
                    std_move_only_function_int__int__::operator_call(
                        LvalueRef::bind(l.as_pointer()),
                        2,
                    )
                })
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_33)));
        };
        std_move_only_function_int__int__::operator_assign_8(
            LvalueRef::bind(l.as_pointer()),
            Ptr::<()>::null().to_any(),
        );
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        };
    }
    object!(v, (std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ ), |v| { temporary!(__tmp_34: Value<FnPtr<fn(ParameterObject<Vec<i8> >,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_4_1(v.clone(), RvalueRef::bind(temporary!(__tmp_34 = Rc::new(RefCell::new(FnPtr::<fn(ParameterObject<Vec<i8> >,) -> i32 >::new ( | s : ParameterObject<Vec<i8> > , | -> i32 { { let s = s.as_pointer(); { {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*s.upgrade().deref()) ))));} ;
 {libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((( '\n' as i8 ) )));} } ;
return 1 ;
} } ) ))) ))  });
    {
        temporary!(__tmp_35: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_35 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"text")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_call ( LvalueRef::bind(v .as_pointer() ) , ParameterObject::bind(__tmp_35.as_pointer()) , )
        })
    };
    {
        match ({
            let mut __tmp_37 = { ((Color_Red as u8) as i32) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_37)));
            libcc2rs::cout()
        },)
        {
            (__tmp_36,) => {
                __tmp_36.with_mut(|__v: &mut Stream| __v.put((Plain_P as i32)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn invoke_68(f: LvalueRef<FnPtr<fn() -> i32>>) -> i32 {
    let f = f.as_pointer();
    return ({ __invoke_1(LvalueRef::bind((f).clone())) });
}
pub fn invoke_69(f: LvalueRef<Quals>) -> i32 {
    let f = f.as_pointer();
    return ({ __invoke_2(LvalueRef::bind((f).clone())) });
}
pub fn invoke_70(f: LvalueRef<Const<Quals>>) -> i32 {
    let f = f.const_cast();
    return ({ __invoke_3(LvalueRef::bind((f).clone())) });
}
pub fn invoke_71(f: RvalueRef<Quals>) -> i32 {
    let f = f.as_pointer();
    return ({ __invoke_4(RvalueRef::bind((f).clone())) });
}
pub fn invoke_72(f: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>, args: RvalueRef<i32>) -> i32 {
    let f = f.const_cast();
    let args = args.as_pointer();
    return ({
        __invoke_5(
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn invoke_73(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return ({
        __invoke_6(
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn invoke_74(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return ({
        __invoke_7(
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn invoke_75(
    f: LvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<Obj>>, i32) -> i32>>>,
    args_1: LvalueRef<Const<Obj>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.const_cast();
    let args_2 = args_2.as_pointer();
    return ({
        __invoke_8(
            LvalueRef::bind((f).clone()),
            LvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        )
    });
}
pub fn invoke_76(f: LvalueRef<Loud>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return ({
        __invoke_9(
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn invoke_77(
    f: LvalueRef<FnPtr<fn(ParameterObject<Vec<i8>>) -> i32>>,
    args: RvalueRef<Vec<i8>>,
) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return ({
        __invoke_10(
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        )
    });
}
impl MoveAssignable for std_move_only_function_int____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_move_only_function_int____::move_assign is never defined")
    }
}
impl MoveAssignable for std_move_only_function_int____const_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_move_only_function_int____const_::move_assign is never defined")
    }
}
impl MoveAssignable for std_move_only_function_int____refref_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_move_only_function_int____refref_::move_assign is never defined")
    }
}
impl MoveAssignable for std_move_only_function_int__const_Obj_ref__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_move_only_function_int__const_Obj_ref__int__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_move_only_function_int__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_move_only_function_int__int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_move_only_function_int__int__const_noexcept_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_move_only_function_int__int__const_noexcept_::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_move_only_function_void__std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_move_only_callable_int___std_default_delete_std___cpp2rust_move_only_callable_int___::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___std_default_delete_std___cpp2rust_move_only_callable_int__const_Obj_ref__int___::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_move_only_callable_int__int___std_default_delete_std___cpp2rust_move_only_callable_int__int___::move_assign is never defined") } }
impl MoveAssignable for std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_default_delete_std___cpp2rust_move_only_callable_void__std_basic_string_char__std_char_traits_char___std_allocator_char_____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = __accepts_15.with(|_| ());
    let _ = __accepts_19.with(|_| ());
    let _ = __accepts_23.with(|_| ());
    let _ = __accepts_27.with(|_| ());
    let _ = __accepts_31.with(|_| ());
    let _ = __accepts_34.with(|_| ());
    let _ = __accepts_38.with(|_| ());
    let _ = __accepts_42.with(|_| ());
    let _ = __accepts_46.with(|_| ());
    let _ = __accepts_50.with(|_| ());
    let _ = __accepts_54.with(|_| ());
    let _ = __accepts_58.with(|_| ());
    let _ = __cpp2rust_is_empty_callable_62.with(|_| ());
    let _ = __cpp2rust_is_empty_callable_63.with(|_| ());
    let _ = __cpp2rust_is_empty_callable_64.with(|_| ());
    let _ = __cpp2rust_is_empty_callable_65.with(|_| ());
    let _ = __cpp2rust_is_empty_callable_66.with(|_| ());
    let _ = __cpp2rust_is_empty_callable_67.with(|_| ());
}
