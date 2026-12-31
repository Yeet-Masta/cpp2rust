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
#[byte_size(1)]
pub struct std_identity {}
impl std_identity {
    pub fn operator_call_1_int(this: LvalueRef<Const<Self>>, t_: RvalueRef<i32>) -> RvalueRef<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return RvalueRef::bind((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_sentinel_t {}
libcc2rs::shared_static!(
    pub static default_sentinel_0: Value<std_default_sentinel_t> =
        Rc::new(RefCell::new(<std_default_sentinel_t>::default()));
);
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
pub struct std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ { #[offset(0)] #[byte_size(1)] pub __base : std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ , #[offset(0)] #[byte_size(1)] pub __base_1 : std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ , #[offset(0)] #[byte_size(1)] pub __base_2 : std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ , #[offset(0)] #[byte_size(16)] pub _M_current : std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator , #[offset(16)] _M_length : i64 , }
impl Upcast<std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ {  fn upcast(__p: Ptr< std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ > ) -> Ptr< std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ {  fn downcast(__p: Ptr< std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ > ) -> Ptr< std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_>(offset_of_field!(std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_, __base))) } }
impl Upcast<std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ {  fn upcast(__p: Ptr< std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ > ) -> Ptr< std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base_1)) } }
impl Downcast<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ {  fn downcast(__p: Ptr< std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ > ) -> Ptr< std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_>(offset_of_field!(std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_, __base_1))) } }
impl Upcast<std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ {  fn upcast(__p: Ptr< std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ > ) -> Ptr< std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base_2)) } }
impl Downcast<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_> for std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ {  fn downcast(__p: Ptr< std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ > ) -> Ptr< std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_>(offset_of_field!(std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_, __base_2))) } }
impl std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ { pub  fn constructor_2(this: Ptr<Self>, i_: ParameterObject<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >, mut n_: i64 , ) { let i_ = i_.as_pointer(); field!(this, __base).write(<std___detail___counted_iter_value_type_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >::default() ); field!(this, __base_1).write(<std___detail___counted_iter_concept_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >::default() ); field!(this, __base_2).write(<std___detail___counted_iter_cat_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >::default() ); std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator::constructor_5(field_ptr!(this, _M_current), RvalueRef::bind((i_ ).clone() )) ;
field!(this, _M_length).write(n_ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } } pub fn base_5 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , _M_current) ) ;
} pub fn count ( this: LvalueRef<Const<Self>> , ) -> i64 { let this = this.const_cast(); return this .with(|__s| __s . _M_length ) ;
} pub fn operator_deref_8 ( this: LvalueRef<Self> , ) -> RvalueRef<i32 > { let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return RvalueRef ::bind ( (( { std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) } ) ).as_pointer() ) ;
} pub fn operator_deref_9 ( this: LvalueRef<Const<Self>> , ) -> RvalueRef<i32 > { let this = this.const_cast(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return RvalueRef ::bind ( (( { std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) } ) ).as_pointer() ) ;
} pub fn operator_inc_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ > { let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator :: operator_inc_8 ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) ;
field!(this , _M_length) .with_mut(|__v| { __v. prefix_dec (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_12 ( this: LvalueRef<Self> , mut _a0 : i32 , ) { let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } field!(this , _M_length) .with_mut(|__v| { __v. prefix_dec (); }) ;
match ::libcc2rs::catch::<()>(&["...", ], ||  { std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator :: operator_post_inc_9 ( LvalueRef::bind(field_ptr!(this , _M_current) ) , 0 , ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next }) { Ok(::libcc2rs::Flow::Next) => {} Ok(::libcc2rs::Flow::Return(__value)) => { return __value ;
} Err(__caught) => { { field!(this , _M_length) .with_mut(|__v| { __v. prefix_inc (); }) ;
::libcc2rs::rethrow() ;
} } _ => unreachable!(), } ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, __base_1).write({ (*_a0.upgrade().deref()) . __base_1  } ); field!(this, __base_2).write({ (*_a0.upgrade().deref()) . __base_2  } ); std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator::constructor_5(field_ptr!(this, _M_current), RvalueRef::bind(field_ptr!(_a0 , _M_current) )) ;
field!(this, _M_length).write({ (*_a0.upgrade().deref()) . _M_length  } ); } }
pub fn __invoke_1(f: LvalueRef<std_identity>, args: RvalueRef<i32>) -> RvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return RvalueRef::bind(
            ({
                std_identity::operator_call_1_int(
                    LvalueRef::bind((f).clone()),
                    RvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_2(f: LvalueRef<Ptr<FnPtr<fn(i32) -> i32>>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            reference_wrapper_operator_Call_3(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_4(f: LvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
libcc2rs::shared_static!(
    pub static disable_sized_range_5: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_generator_int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_generator_const_int_ref__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_generator_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_generator_int__Iterator>,
        t_: LvalueRef<std_generator_int__void__void_>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_generator_int__void__void_::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_generator_const_int_ref__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_generator_const_int_ref__Iterator>,
        t_: LvalueRef<std_generator_const_int_ref__void__void_>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_generator_const_int_ref__void__void_::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >,
        t_: LvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                ({
                    std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::begin ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                });
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__End {}
impl std_ranges___access__End {
    fn _S_noexcept_1_class_std_generator_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_generator_const_int_ref__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_generator_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_generator_int__void__void_>,
    ) -> std_default_sentinel_t {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({ std_generator_int__void__void_::end(LvalueRef::bind((t_).clone())) });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_generator_const_int_ref__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_generator_const_int_ref__void__void_>,
    ) -> std_default_sentinel_t {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_generator_const_int_ref__void__void_::end(LvalueRef::bind((t_).clone()))
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    ) -> std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel
    {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return ({
                    std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::end ( LvalueRef::bind((t_ ).clone()) , )
                });
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Size {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Empty {}
libcc2rs::shared_static!(
    pub static begin_6: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
libcc2rs::shared_static!(
    pub static end_7: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
libcc2rs::shared_static!(
    pub static size_8: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
libcc2rs::shared_static!(
    pub static empty_9: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_generator_int__void__void__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_generator_int_ref__void__void__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_generator_const_int_ref__void__void__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_generator_const_int_ref__int__void__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____
{}
libcc2rs::shared_static!(
    pub static enable_view_10: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
libcc2rs::shared_static!(
    pub static enable_view_11: Value<bool> = Rc::new(RefCell::new((false) || (true)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CBegin {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CEnd {}
libcc2rs::shared_static!(
    pub static cbegin_12: Value<std_ranges___access__CBegin> =
        Rc::new(RefCell::new(<std_ranges___access__CBegin>::default()));
);
libcc2rs::shared_static!(
    pub static cend_13: Value<std_ranges___access__CEnd> =
        Rc::new(RefCell::new(<std_ranges___access__CEnd>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
libcc2rs::shared_static!(
    pub static advance_14: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___distance_fn {}
libcc2rs::shared_static!(
    pub static distance_15: Value<std_ranges___distance_fn> =
        Rc::new(RefCell::new(<std_ranges___distance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
libcc2rs::shared_static!(
    pub static prev_16: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___find_if_fn {}
impl std_ranges___find_if_fn {
    pub fn operator_call_1_class_std_generator_int__Iterator_struct_std_default_sentinel_t_struct_std_identity_class_std_reference_wrapper_class__lambda_at_std_generator_cpp_100_47__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_generator_int__Iterator>,
        first_: ParameterObject<std_generator_int__Iterator>,
        mut last_: std_default_sentinel_t,
        pred_: Ptr<FnPtr<fn(i32) -> i32>>,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<Ptr<FnPtr<fn(i32) -> i32>>> = Rc::new(RefCell::new(pred_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while (!({ operator_eq_17(LvalueRef::bind((first_).clone()), last_) }))
            && (!(({
                __invoke_2(
                    LvalueRef::bind(pred_.as_pointer()),
                    RvalueRef::bind(
                        ({
                            __invoke_1(
                                LvalueRef::bind(proj_.as_pointer()),
                                RvalueRef::bind(
                                    ({
                                        std_generator_int__Iterator::operator_deref(
                                            LvalueRef::bind((first_).clone()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            }) != 0))
        {
            std_generator_int__Iterator::operator_inc_5(LvalueRef::bind((first_).clone()));
        }
        std_generator_int__Iterator::constructor_2(
            __return.clone(),
            RvalueRef::bind((first_).clone()),
        );
        return;
    }
}
libcc2rs::shared_static!(
    pub static find_if_18: Value<std_ranges___find_if_fn> =
        Rc::new(RefCell::new(<std_ranges___find_if_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ {
    #[offset(0)]
    #[byte_size(8)]
    pub range: Ptr<std_generator_int__void__void_>,
    #[offset(8)]
    #[byte_size(1)]
    pub allocator: CxxAllocator<u8>,
}
impl std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, range).write(({ (*_a0.upgrade().deref()).range.clone() }).clone());
        field!(this, allocator).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(16)]
pub struct std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__
{
    #[offset(0)]
    #[byte_size(8)]
    pub range: Ptr<CxxVector<i32>>,
    #[offset(8)]
    #[byte_size(1)]
    pub allocator: CxxAllocator<u8>,
}
impl std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, range).write(({ (*_a0.upgrade().deref()).range.clone() }).clone());
        field!(this, allocator).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__
{
    #[offset(0)]
    #[byte_size(8)]
    pub range: Ptr<std_generator_const_int_ref__void__void_>,
    #[offset(8)]
    #[byte_size(1)]
    pub allocator: CxxAllocator<u8>,
}
impl
    std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__
{
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, range).write(({ (*_a0.upgrade().deref()).range.clone() }).clone());
        field!(this, allocator).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_void_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_void_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, address_).write(AnyPtr::default());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        mut _a0: AnyPtr,
    ) -> LvalueRef<std_coroutine_handle_void_> {
        let this = this.as_pointer();
        field!(this, address_).write(AnyPtr::default());
        return LvalueRef::bind((this).clone());
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return this.with(|__s| __s.address_.clone());
    }
    pub fn from_address(mut address: AnyPtr) -> std_coroutine_handle_void_ {
        let mut result: std_coroutine_handle_void_ = <std_coroutine_handle_void_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.address_.clone())).is_null());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done((this.with(|__s| __s.address_.clone())));
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
}
impl Default for std_coroutine_handle_void_ {
    fn default() -> Self {
        {
            std_coroutine_handle_void_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_std_noop_coroutine_promise_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_std_noop_coroutine_promise_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return ({
            std_coroutine_handle_void_::from_address(this.with(|__s| __s.address_.clone()))
        });
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<std_noop_coroutine_promise> {
        let this = this.const_cast();
        return LvalueRef::bind(__cpp2rust_noop_promise_19.with(|v| v.as_pointer()));
    }
    pub fn address(this: LvalueRef<Const<Self>>) -> AnyPtr {
        let this = this.const_cast();
        return this.with(|__s| __s.address_.clone());
    }
}
impl Default for std_coroutine_handle_std_noop_coroutine_promise_ {
    fn default() -> Self {
        {
            std_coroutine_handle_std_noop_coroutine_promise_ {
                address_: <AnyPtr as libcc2rs::coroutine::Handle>::noop(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_std_generator_int__void__void__promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_std_generator_int__void__void__promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<std_generator_int__promise_type>,
    ) -> std_coroutine_handle_std_generator_int__void__void__promise_type_ {
        let promise = promise.as_pointer();
        return ({
            std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(
                    (((promise).clone()).to_any()),
                ),
            )
        });
    }
    pub fn from_address(
        mut address: AnyPtr,
    ) -> std_coroutine_handle_std_generator_int__void__void__promise_type_ {
        let mut result: std_coroutine_handle_std_generator_int__void__void__promise_type_ =
            <std_coroutine_handle_std_generator_int__void__void__promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return ({
            std_coroutine_handle_void_::from_address(this.with(|__s| __s.address_.clone()))
        });
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.address_.clone())).is_null());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done((this.with(|__s| __s.address_.clone())));
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<std_generator_int__promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise((this.with(|__s| __s.address_.clone())))
                .reinterpret_cast::<std_generator_int__promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_std_generator_int__void__void__promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_std_generator_int__void__void__promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_
{
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn from_promise ( promise: LvalueRef<std_generator_std_basic_string_char___promise_type >, ) -> std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ { let promise = promise.as_pointer(); return ( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((((promise ).clone()) ).to_any() )) , ) } ) ;
} pub fn from_address ( mut address : AnyPtr , ) -> std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ { let mut result : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ = <std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ >::default() ;
;
;
result . address_ = (address ).clone() ;
return result ;
} pub fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this = this.const_cast(); return ( { std_coroutine_handle_void_::from_address ( this .with(|__s| __s . address_ .clone()) , ) } ) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( this .with(|__s| __s . address_ .clone()) ).is_null() ) ;
} pub fn done ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return libcc2rs::coroutine::done((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn resume ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::resume((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn destroy ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::destroy((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_generator_std_basic_string_char___promise_type > { let this = this.const_cast(); return LvalueRef ::bind ( libcc2rs::coroutine::promise((this .with(|__s| __s . address_ .clone()) )) .reinterpret_cast::<std_generator_std_basic_string_char___promise_type>() ) ;
} }
impl Default for std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ { fn default() -> Self { { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ { address_ : AnyPtr::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_
{
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn from_promise ( promise: LvalueRef<std_generator_const_std_basic_string_char__ref__promise_type >, ) -> std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ { let promise = promise.as_pointer(); return ( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::from_address ( <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((((promise ).clone()) ).to_any() )) , ) } ) ;
} pub fn from_address ( mut address : AnyPtr , ) -> std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ { let mut result : std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ = <std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ >::default() ;
;
;
result . address_ = (address ).clone() ;
return result ;
} pub fn to_std_coroutine_handle_void_ ( this: LvalueRef<Const<Self>> , ) -> std_coroutine_handle_void_ { let this = this.const_cast(); return ( { std_coroutine_handle_void_::from_address ( this .with(|__s| __s . address_ .clone()) , ) } ) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ! ( ( this .with(|__s| __s . address_ .clone()) ).is_null() ) ;
} pub fn done ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return libcc2rs::coroutine::done((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn resume ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::resume((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn destroy ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); libcc2rs::coroutine::destroy((this .with(|__s| __s . address_ .clone()) )) ;
} pub fn promise ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_generator_const_std_basic_string_char__ref__promise_type > { let this = this.const_cast(); return LvalueRef ::bind ( libcc2rs::coroutine::promise((this .with(|__s| __s . address_ .clone()) )) .reinterpret_cast::<std_generator_const_std_basic_string_char__ref__promise_type>() ) ;
} }
impl Default for std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ { fn default() -> Self { { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ { address_ : AnyPtr::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<std_generator_int_ref__promise_type>,
    ) -> std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
        let promise = promise.as_pointer();
        return ({
            std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(
                    (((promise).clone()).to_any()),
                ),
            )
        });
    }
    pub fn from_address(
        mut address: AnyPtr,
    ) -> std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
        let mut result: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ =
            <std_coroutine_handle_std_generator_int_ref__void__void__promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return ({
            std_coroutine_handle_void_::from_address(this.with(|__s| __s.address_.clone()))
        });
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.address_.clone())).is_null());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done((this.with(|__s| __s.address_.clone())));
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
    pub fn promise(this: LvalueRef<Const<Self>>) -> LvalueRef<std_generator_int_ref__promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise((this.with(|__s| __s.address_.clone())))
                .reinterpret_cast::<std_generator_int_ref__promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<std_generator_const_int_ref__promise_type>,
    ) -> std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
        let promise = promise.as_pointer();
        return ({
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(((((promise ).clone()) ).to_any() )) , )
        });
    }
    pub fn from_address(
        mut address: AnyPtr,
    ) -> std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
        let mut result : std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ = <std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ >::default() ;
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return ({
            std_coroutine_handle_void_::from_address(this.with(|__s| __s.address_.clone()))
        });
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.address_.clone())).is_null());
    }
    pub fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return libcc2rs::coroutine::done((this.with(|__s| __s.address_.clone())));
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::resume((this.with(|__s| __s.address_.clone())));
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
    pub fn promise(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_generator_const_int_ref__promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise((this.with(|__s| __s.address_.clone())))
                .reinterpret_cast::<std_generator_const_int_ref__promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
    #[offset(0)]
    #[byte_size(8)]
    address_: AnyPtr,
}
impl std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn from_promise(
        promise: LvalueRef<std_generator_const_int_ref__int__promise_type>,
    ) -> std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
        let promise = promise.as_pointer();
        return ({
            std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::from_address(
                <AnyPtr as libcc2rs::coroutine::Handle>::from_promise(
                    (((promise).clone()).to_any()),
                ),
            )
        });
    }
    pub fn from_address(
        mut address: AnyPtr,
    ) -> std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
        let mut result: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ =
            <std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_>::default();
        result.address_ = (address).clone();
        return result;
    }
    pub fn to_std_coroutine_handle_void_(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_void_ {
        let this = this.const_cast();
        return ({
            std_coroutine_handle_void_::from_address(this.with(|__s| __s.address_.clone()))
        });
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.address_.clone())).is_null());
    }
    pub fn destroy(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        libcc2rs::coroutine::destroy((this.with(|__s| __s.address_.clone())));
    }
    pub fn promise(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std_generator_const_int_ref__int__promise_type> {
        let this = this.const_cast();
        return LvalueRef::bind(
            libcc2rs::coroutine::promise((this.with(|__s| __s.address_.clone())))
                .reinterpret_cast::<std_generator_const_int_ref__int__promise_type>(),
        );
    }
}
impl Default for std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
    fn default() -> Self {
        {
            std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
                address_: AnyPtr::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_noop_coroutine_promise {}
libcc2rs::shared_static!(
    pub static __cpp2rust_noop_promise_19: Value<std_noop_coroutine_promise> =
        Rc::new(RefCell::new(<std_noop_coroutine_promise>::default()));
);
pub fn noop_coroutine_20() -> std_coroutine_handle_std_noop_coroutine_promise_ {
    return <std_coroutine_handle_std_noop_coroutine_promise_>::default();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_suspend_always {}
impl std_suspend_always {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(this: LvalueRef<Const<Self>>, mut _a0: std_coroutine_handle_void_) {
        let this = this.const_cast();
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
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
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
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
            if __type == ::std::any::TypeId::of::<std_exception>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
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
impl Upcast<std_exception> for std_runtime_error {
    fn upcast(__p: Ptr<std_runtime_error>) -> Ptr<std_exception> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_runtime_error> for std_exception {
    fn downcast(__p: Ptr<std_exception>) -> Ptr<std_runtime_error> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_runtime_error>(offset_of_field!(std_runtime_error, __base))
        })
    }
}
impl Polymorphic for std_runtime_error {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std_runtime_error>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_runtime_error>>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        field!(this, __what).write(((*_a0.upgrade().deref()).__what).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __what)));
            }
        });
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_runtime_error>) {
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
        field!(field!(this, __base), __vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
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
libcc2rs::shared_static!(
    pub static __is_span_21: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32) -> i32>,
}
impl std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
            {
                return (x % 2);
            }
        }));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32) -> i32>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> i32>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
libcc2rs::shared_static!(
    pub static empty_22: Value<std_ranges_empty_view_std_tuple___> =
        Rc::new(RefCell::new(<std_ranges_empty_view_std_tuple___>::default()));
);
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,) -> i32 > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___> for std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ { pub fn operator_call_2_class_std_generator_int_ ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ > , r_: RvalueRef<std_generator_int__void__void_ >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_0: Value<std_ranges_views__Filter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__Filter :: operator_call_1_class_std_generator_int__const_class__lambda_at_std_generator_cpp_100_47__ref ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(<std_ranges_views__Filter >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ >::default() );
        field!(this, _M_arg).write((arg_.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ , #[offset(0)] pub _M_arg : i32 , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__> for std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {  fn upcast(__p: Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ > ) -> Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ {  fn downcast(__p: Ptr< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ > ) -> Ptr< std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>(offset_of_field!(std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_, __base))) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub fn operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ >,
        r_: RvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_1: Value<std_ranges_views__Take > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_views__Take :: operator_call_1_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___long ( LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(<std_ranges_views__Take >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ( this .with(|__s| __s . _M_arg ) as i64 ) , )
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__
{}
pub fn operator_bitor_25(
    __return: Ptr< std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    r_: RvalueRef<std_generator_int__void__void_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ :: operator_call_2_class_std_generator_int_ ( LvalueRef::bind((self__ ).clone()) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_26(
    __return: Ptr< std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ >,
    r_: RvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ :: operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47__ ( LvalueRef::bind((self__ ).clone()) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
    pub fn operator_call_1_class__lambda_at_std_generator_cpp_100_47_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> i32 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_::constructor_1_1(
                __v.as_pointer(),
                0,
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__CachedPosition_std_generator_int__void__void__ {}
impl std_ranges___detail__CachedPosition_std_generator_int__void__void__ {
    pub fn _M_has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn _M_get(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_generator_int__Iterator>,
        _a0: LvalueRef<Const<std_generator_int__void__void_>>,
    ) {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        unreachable!();
        panic!("ub: non-void function does not return a value")
    }
    pub fn _M_set(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<std_generator_int__void__void_>>,
        _a1: LvalueRef<Const<std_generator_int__Iterator>>,
    ) {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        let _a1 = _a1.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__ {}
pub fn operator_eq_27(
    x_: LvalueRef<Const<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return ({
        std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel::__equal ( LvalueRef::bind((y_ ).clone()) , LvalueRef ::bind ( (x_ ).clone() ) , )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
struct std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel {
    #[offset(0)]
    #[byte_size(1)]
    _M_end: std_default_sentinel_t,
}
impl std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel {
    fn __equal(
        this: LvalueRef<Const<Self>>,
        i_: LvalueRef<Const<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >>,
    ) -> bool {
        let this = this.const_cast();
        let i_ = i_.const_cast();
        return ({
            operator_eq_17(
                LvalueRef::bind(field_ptr!(i_, _M_current)),
                this.with(|__s| __s._M_end),
            )
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut parent_: Ptr< std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    ) {
        field!(this, _M_end).write(
            ({
                std_ranges___access__End::operator_call_2_class_std_generator_int__ref(
                    LvalueRef::bind(end_7.with(|v| v.as_pointer())),
                    LvalueRef::bind(field_ptr!(parent_, _M_base)),
                )
            }),
        );
    }
}
impl Default
    for std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel
{
    fn default() -> Self {
        {
            std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel { _M_end : <std_default_sentinel_t >::default() , }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
struct std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator { #[offset(0)] #[byte_size(1)] pub __base : std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__ , #[offset(0)] #[byte_size(8)] pub _M_current : std_generator_int__Iterator , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ > , }
impl Upcast<std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__>
    for std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator
{
    fn upcast(
        __p: Ptr< std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >,
    ) -> Ptr<std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<
        std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator,
    > for std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__
{
    fn downcast(
        __p: Ptr<std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__>,
    ) -> Ptr<
        std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator,
    > {
        (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator>(offset_of_field!(std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator, __base)))
    }
}
impl std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator {
    fn _S_iter_concept() -> InputIteratorTag {
        {
            {
                return InputIteratorTag;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut parent_: Ptr< std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
        current_: ParameterObject<std_generator_int__Iterator>,
    ) {
        let current_ = current_.as_pointer();
        field!(this, __base).write(
            <std_ranges___detail___filter_view_iter_cat_std_generator_int__void__void__>::default(),
        );
        std_generator_int__Iterator::constructor_2(
            field_ptr!(this, _M_current),
            RvalueRef::bind((current_).clone()),
        );
        field!(this, _M_parent).write((parent_).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> RvalueRef<i32> {
        let this = this.const_cast();
        return RvalueRef::bind(
            ({
                std_generator_int__Iterator::operator_deref(LvalueRef::bind(field_ptr!(
                    this, _M_current
                )))
            })
            .as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator,
    > {
        let this = this.as_pointer();
        {
            temporary!(__tmp_3: Value<std_generator_int__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<std_generator_int__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_2,
                    ({
                        temporary!(
                            __tmp_3,
                            std_generator_int__Iterator::constructor_2(
                                __tmp_3.as_pointer(),
                                RvalueRef::bind(
                                    ({
                                        std_generator_int__Iterator::operator_inc_5(
                                            LvalueRef::bind(field_ptr!(this, _M_current)),
                                        )
                                    })
                                    .as_pointer()
                                )
                            )
                        );
                        std_ranges___find_if_fn :: operator_call_1_class_std_generator_int__Iterator_struct_std_default_sentinel_t_struct_std_identity_class_std_reference_wrapper_class__lambda_at_std_generator_cpp_100_47__ ( LvalueRef::bind(find_if_18.with(|v| v.as_pointer()) ) , __tmp_2.as_pointer() , ParameterObject::bind(__tmp_3.as_pointer()) , ( { std_ranges___access__End :: operator_call_2_class_std_generator_int__ref ( LvalueRef::bind(end_7.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_base) ) , ) } ) , ( { ref_28 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this .with(|__s| __s . _M_parent .clone()) , _M_pred) ) , ) } ) ).as_pointer() ) , ) } ) , <std_identity >::default() , )
                    })
                );
                assign!(*field_ptr!(this, _M_current) = RvalueRef(__tmp_2))
            })
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator :: operator_inc_8 ( LvalueRef::bind((this ).clone()) , ) ;
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        std_generator_int__Iterator::constructor_2(
            field_ptr!(this, _M_current),
            RvalueRef::bind(field_ptr!(_a0, _M_current)),
        );
        field!(this, _M_parent).write({ (*_a0.upgrade().deref())._M_parent.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_generator_int__void__void_ , #[offset(0)] #[byte_size(1)] _M_pred : std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__ , #[offset(0)] #[byte_size(1)] _M_cached_begin : std_ranges___detail__CachedPosition_std_generator_int__void__void__ , }
impl Upcast<std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___> for std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ {  fn upcast(__p: Ptr< std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ > ) -> Ptr< std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__> for std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ > ) -> Ptr< std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__>(offset_of_field!(std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__, __base))) } }
impl std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        base_: ParameterObject<std_generator_int__void__void_>,
        pred_: FnPtr<fn(i32) -> i32>,
    ) {
        let base_ = base_.as_pointer();
        let pred_: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(pred_));
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ >::default() );
        std_generator_int__void__void_::constructor_2(
            field_ptr!(this, _M_base),
            RvalueRef::bind((base_).clone()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, _M_base)));
            }
        });
        std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__::constructor_3(
            field_ptr!(this, _M_pred),
            RvalueRef::bind(pred_.as_pointer()),
        );
        field!(this, _M_cached_begin).write(
            <std_ranges___detail__CachedPosition_std_generator_int__void__void__>::default(),
        );
    }
    pub fn begin(
        this: LvalueRef<Self>,
        __return: Ptr< std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator >,
    ) {
        let this = this.as_pointer();
        if ({
            std_ranges___detail__CachedPosition_std_generator_int__void__void__::_M_has_value(
                LvalueRef::bind(field_ptr!(this, _M_cached_begin)),
            )
        }) {
            {
                temporary!(__tmp_4: Value<std_generator_int__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator::constructor_2(__return.clone(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_4, ( { std_ranges___detail__CachedPosition_std_generator_int__void__void__::_M_get ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , __tmp_4.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) )) )
            };
            return;
        }
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        object!(it_, (std_generator_int__Iterator), |it_| {
            temporary!(__tmp_5: Value<std_generator_int__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_5,
                    std_ranges___access__Begin::operator_call_2_class_std_generator_int__ref(
                        LvalueRef::bind(begin_6.with(|v| v.as_pointer())),
                        __tmp_5.as_pointer(),
                        LvalueRef::bind(field_ptr!(this, _M_base)),
                    )
                );
                std_ranges___find_if_fn :: operator_call_1_class_std_generator_int__Iterator_struct_std_default_sentinel_t_struct_std_identity_class_std_reference_wrapper_class__lambda_at_std_generator_cpp_100_47__ ( LvalueRef::bind(find_if_18.with(|v| v.as_pointer()) ) , it_.clone() , ParameterObject::bind(__tmp_5.as_pointer()) , ( { std_ranges___access__End :: operator_call_2_class_std_generator_int__ref ( LvalueRef::bind(end_7.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) , ( { ref_28 ( LvalueRef ::bind ( (( { std_ranges___detail___box__lambda_at_std_generator_cpp_100_47__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this , _M_pred) ) , ) } ) ).as_pointer() ) , ) } ) , <std_identity >::default() , )
            })
        });
        ({
            std_ranges___detail__CachedPosition_std_generator_int__void__void__::_M_set(
                LvalueRef::bind(field_ptr!(this, _M_cached_begin)),
                LvalueRef::bind(field_ptr!(this, _M_base)),
                LvalueRef::bind(it_.as_pointer()),
            )
        });
        {
            temporary!(__tmp_6: Value<std_generator_int__Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator::constructor_2(__return.clone(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_6, std_generator_int__Iterator::constructor_2(__tmp_6.as_pointer(), RvalueRef::bind(it_ .as_pointer() )) )) )
        };
        return;
    }
    pub fn end(
        this: LvalueRef<Self>,
    ) -> std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel
    {
        let this = this.as_pointer();
        {
            return {
                let __v: Value<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel::constructor_2(__v.as_pointer(), (this ).clone() ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        std_generator_int__void__void_::constructor_2(
            field_ptr!(this, _M_base),
            RvalueRef::bind(field_ptr!(_a0, _M_base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, _M_base)));
            }
        });
        field!(this, _M_pred).write({ (*_a0.upgrade().deref())._M_pred.clone() });
        field!(this, _M_cached_begin).write({ (*_a0.upgrade().deref())._M_cached_begin });
    }
}
libcc2rs::shared_static!(
    pub static _S_arity_29: Value<i32> = Rc::new(RefCell::new(2));
);
libcc2rs::shared_static!(
    pub static _S_has_simple_extra_args_30: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Filter {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_>
    for std_ranges_views__Filter
{
    fn upcast(
        __p: Ptr<std_ranges_views__Filter>,
    ) -> Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_views__Filter>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_
{
    fn downcast(
        __p: Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_>,
    ) -> Ptr<std_ranges_views__Filter> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_views__Filter>(offset_of_field!(
                std_ranges_views__Filter,
                __base
            ))
        })
    }
}
impl std_ranges_views__Filter {
    pub fn operator_call_1_class_std_generator_int__const_class__lambda_at_std_generator_cpp_100_47__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
        r_: RvalueRef<std_generator_int__void__void_>,
        p_: LvalueRef<Const<FnPtr<fn(i32) -> i32>>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let p_ = p_.const_cast();
        {
            temporary!(__tmp_7: Value<std_generator_int__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_7, std_generator_int__void__void_::constructor_2(__tmp_7.as_pointer(), RvalueRef::bind((r_ ).clone() )) )) , { (*p_.upgrade().deref()) .copy_from()  })
        };
        return;
    }
}
libcc2rs::shared_static!(
    pub static filter_31: Value<std_ranges_views__Filter> =
        Rc::new(RefCell::new(<std_ranges_views__Filter>::default()));
);
pub fn operator_eq_32(
    y_: LvalueRef<Const<std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ >>,
    x_: LvalueRef<Const<std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ >>,
) -> bool {
    let y_ = y_.const_cast();
    let x_ = x_.const_cast();
    return (({
        std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_::count ( LvalueRef::bind((y_ ).clone()) , )
    }) == 0_i64)
        || ({
            operator_eq_27 ( LvalueRef ::bind ( (( { std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_::base_5 ( LvalueRef::bind((y_ ).clone()) , ) } ) ).const_cast() ) , LvalueRef ::bind ( field_ptr!(x_ , _M_end) ) , )
        });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(1)]
    _M_end:
        std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel,
}
impl std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut end_: std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel , ) { field!(this, _M_end).write(end_ ); } }
impl Default for std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ { fn default() -> Self { { std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ { _M_end : <std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Sentinel >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ , #[offset(8)] _M_count : i64 , }
impl Upcast<std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____> for std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ {  fn upcast(__p: Ptr< std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ > ) -> Ptr< std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___> for std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____ > ) -> Ptr< std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___>(offset_of_field!(std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___, __base))) } }
impl std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ { pub  fn constructor_2(this: Ptr<Self>, base_: ParameterObject<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >, mut count_: i64 , ) { let base_ = base_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____ >::default() ); std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::constructor_5(field_ptr!(this, _M_base), RvalueRef::bind((base_ ).clone() )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, _M_base)));
 } }); field!(this, _M_count).write(count_ ); } pub fn begin_5 ( this: LvalueRef<Self> , __return: Ptr< std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ > , ) { let this = this.as_pointer(); { { temporary!(__tmp_8: Value<std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_8, std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref ( LvalueRef::bind(begin_6.with(|v| v.as_pointer()) ) , __tmp_8.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , this .with(|__s| __s . _M_count ) ) } ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn end_7 ( this: LvalueRef<Self> , ) -> std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ { let this = this.as_pointer(); { return { let __v: Value<std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_::constructor_2(__v.as_pointer(), ( { std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___ref ( LvalueRef::bind(end_7.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::constructor_5(field_ptr!(this, _M_base), RvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, _M_base)));
 } }); field!(this, _M_count).write({ (*_a0.upgrade().deref()) . _M_count  } ); } }
libcc2rs::shared_static!(
    pub static __is_empty_view_33: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_basic_string_view_34: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_iota_view_35: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static __is_repeat_view_36: Value<bool> = Rc::new(RefCell::new(false));
);
libcc2rs::shared_static!(
    pub static _S_arity_37: Value<i32> = Rc::new(RefCell::new(2));
);
libcc2rs::shared_static!(
    pub static _S_has_simple_extra_args_38: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Take {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_>
    for std_ranges_views__Take
{
    fn upcast(
        __p: Ptr<std_ranges_views__Take>,
    ) -> Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_ranges_views__Take>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_
{
    fn downcast(
        __p: Ptr<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_>,
    ) -> Ptr<std_ranges_views__Take> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_ranges_views__Take>(offset_of_field!(
                std_ranges_views__Take,
                __base
            ))
        })
    }
}
impl std_ranges_views__Take {
    pub fn operator_call_1_class_std_ranges_filter_view_class_std_generator_int___class__lambda_at_std_generator_cpp_100_47___long(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ >,
        r_: RvalueRef<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ >,
        mut n_: i64,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                {
                    {
                        temporary!(__tmp_9: Value<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_9, std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__::constructor_5(__tmp_9.as_pointer(), RvalueRef::bind((r_ ).clone() )) )) , n_ )
                    };
                    return;
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
libcc2rs::shared_static!(
    pub static take_39: Value<std_ranges_views__Take> =
        Rc::new(RefCell::new(<std_ranges_views__Take>::default()));
);
libcc2rs::shared_static!(
    pub static elements_40: Value<std_ranges_views__Elements_0_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_0_>::default()));
);
libcc2rs::shared_static!(
    pub static elements_41: Value<std_ranges_views__Elements_1_> =
        Rc::new(RefCell::new(<std_ranges_views__Elements_1_>::default()));
);
libcc2rs::shared_static!(
    pub static adjacent_42: Value<std_ranges_views__Adjacent_2_> =
        Rc::new(RefCell::new(<std_ranges_views__Adjacent_2_>::default()));
);
libcc2rs::shared_static!(
    pub static adjacent_transform_43: Value<std_ranges_views__AdjacentTransform_2_> = Rc::new(
        RefCell::new(<std_ranges_views__AdjacentTransform_2_>::default()),
    );
);
pub fn operator_eq_17(
    i: LvalueRef<Const<std_generator_int__Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let i = i.const_cast();
    return ({
        std_coroutine_handle_std_generator_int__void__void__promise_type_::done(LvalueRef::bind(
            field_ptr!(i, handle_),
        ))
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
struct std_generator_int__Iterator {
    #[offset(0)]
    #[byte_size(8)]
    handle_: std_coroutine_handle_std_generator_int__void__void__promise_type_,
}
impl std_generator_int__Iterator {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut handle: std_coroutine_handle_std_generator_int__void__void__promise_type_,
    ) {
        field!(this, handle_).write((handle).clone());
    }
    pub fn constructor_2(this: Ptr<Self>, other: RvalueRef<std_generator_int__Iterator>) {
        let other = other.as_pointer();
        field!(this, handle_).write({ temporary!(__tmp_10: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_10 = Rc::new(RefCell::new(<std_coroutine_handle_std_generator_int__void__void__promise_type_ >::default() ))); exchange_44 ( LvalueRef ::bind ( field_ptr!(other , handle_) ) , RvalueRef ::bind ( __tmp_10.as_pointer() ) , ) } ) } );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> RvalueRef<i32> {
        let this = this.const_cast();
        return RvalueRef::bind(
            ({
                std___generator_promise_int_refref_::value(LvalueRef::bind(field_ptr!(
                    ({
                        std_coroutine_handle_std_generator_int__void__void__promise_type_::promise(
                            LvalueRef::bind(field_ptr!(this, handle_)),
                        )
                    })
                    .as_pointer(),
                    __base
                )))
            }),
        );
    }
    pub fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_generator_int__Iterator> {
        let this = this.as_pointer();
        ({
            std___generator_promise_int_refref_::resume(LvalueRef::bind(field_ptr!(
                ({
                    std_coroutine_handle_std_generator_int__void__void__promise_type_::promise(
                        LvalueRef::bind(field_ptr!(this, handle_)),
                    )
                })
                .as_pointer(),
                __base
            )))
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_6(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_pointer();
        std_generator_int__Iterator::operator_inc_5(LvalueRef::bind((this).clone()));
    }
}
impl MoveAssignable for std_generator_int__Iterator {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_generator_int__Iterator>,
    ) -> LvalueRef<std_generator_int__Iterator> {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            temporary!(__tmp_11: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs = ({
                temporary!(__tmp_11 = Rc::new(RefCell::new(<std_coroutine_handle_std_generator_int__void__void__promise_type_ >::default() )));
                exchange_44(
                    LvalueRef::bind(field_ptr!(other, handle_)),
                    RvalueRef::bind(__tmp_11.as_pointer()),
                )
            });
            field!(this, handle_).write(__rhs)
        };
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct std_generator_int__promise_type_Copy {
    #[offset(0)]
    pub value: i32,
}
impl std_generator_int__promise_type_Copy {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        handle: std_coroutine_handle_std_generator_int__void__void__promise_type_,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let handle: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_> =
            Rc::new(RefCell::new(handle));
        ({
            std___generator_promise_int_refref_::set_value(
                LvalueRef::bind(field_ptr!(
                    ({
                        std_coroutine_handle_std_generator_int__void__void__promise_type_::promise(
                            LvalueRef::bind(handle.as_pointer()),
                        )
                    })
                    .as_pointer(),
                    __base
                )),
                (field_ptr!(this, value)),
            )
        });
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct std_generator_int__promise_type_Nested_std_generator_int__void__void__ {
    #[offset(0)]
    #[byte_size(8)]
    pub generator: std_generator_int__void__void_,
}
impl std_generator_int__promise_type_Nested_std_generator_int__void__void__ {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        handle: std_coroutine_handle_std_generator_int__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_pointer();
        let handle: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_> =
            Rc::new(RefCell::new(handle));
        let nested: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_> =
            Rc::new(RefCell::new(
                ({
                    std_generator_int__void__void_::handle(LvalueRef::bind(field_ptr!(
                        this, generator
                    )))
                }),
            ));
        ({
            std___generator_promise_int_refref_::nest(
                LvalueRef::bind(field_ptr!(
                    ({
                        std_coroutine_handle_std_generator_int__void__void__promise_type_::promise(
                            LvalueRef::bind(nested.as_pointer()),
                        )
                    })
                    .as_pointer(),
                    __base
                )),
                ({
                    std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(handle .as_pointer() ) , )
                }),
                ({
                    std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(nested .as_pointer() ) , )
                }),
                ({
                    std___generator_promise_int_refref_::root ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_int__void__void__promise_type_::promise ( LvalueRef::bind(handle .as_pointer() ) , ) } ) ).as_pointer() , __base) ) , )
                }),
            )
        });
        return ({
            std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(nested .as_pointer() ) , )
        });
    }
    pub fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_12: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std___generator_promise_int_refref_::rethrow(LvalueRef::bind(field_ptr!(
                    ({
                        std_coroutine_handle_std_generator_int__void__void__promise_type_::promise(
                            LvalueRef::bind(temporary!(
                                __tmp_12 = Rc::new(RefCell::new(
                                    ({
                                        std_generator_int__void__void_::handle(LvalueRef::bind(
                                            field_ptr!(this, generator),
                                        ))
                                    })
                                ))
                            )),
                        )
                    })
                    .as_pointer(),
                    __base
                )))
            })
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_generator_int__promise_type_Nested_std_generator_int__void__void__>,
    ) {
        let _a0 = _a0.as_pointer();
        std_generator_int__void__void_::constructor_2(
            field_ptr!(this, generator),
            RvalueRef::bind(field_ptr!(_a0, generator)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, generator)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_generator_int__promise_type {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___generator_promise_int_refref_,
}
impl Upcast<std___generator_promise_int_refref_> for std_generator_int__promise_type {
    fn upcast(
        __p: Ptr<std_generator_int__promise_type>,
    ) -> Ptr<std___generator_promise_int_refref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_generator_int__promise_type> for std___generator_promise_int_refref_ {
    fn downcast(
        __p: Ptr<std___generator_promise_int_refref_>,
    ) -> Ptr<std_generator_int__promise_type> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_generator_int__promise_type>(offset_of_field!(
                std_generator_int__promise_type,
                __base
            ))
        })
    }
}
impl std_generator_int__promise_type {
    pub fn get_return_object(this: LvalueRef<Self>, __return: Ptr<std_generator_int__void__void_>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let handle: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_> =
            Rc::new(RefCell::new(
                ({
                    std_coroutine_handle_std_generator_int__void__void__promise_type_::from_promise(
                        LvalueRef::bind((this).clone()),
                    )
                }),
            ));
        ({
            std___generator_promise_int_refref_::start(
                LvalueRef::bind(field_ptr!(this, __base)),
                ({
                    std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(handle .as_pointer() ) , )
                }),
            )
        });
        std_generator_int__void__void_::constructor_3(__return.clone(), {
            (*handle.borrow()).clone()
        });
        return;
    }
    pub fn yield_value_2(this: LvalueRef<Self>, value: RvalueRef<i32>) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std___generator_promise_int_refref_::set_value(
                LvalueRef::bind(field_ptr!(this, __base)),
                ((value).clone()),
            )
        });
        return <std_suspend_always>::default();
    }
    pub fn yield_value_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> std_generator_int__promise_type_Copy {
        let this = this.as_pointer();
        let value = value.const_cast();
        return std_generator_int__promise_type_Copy {
            value: (value.read()),
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___generator_promise_int_refref_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_generator_int__promise_type>) {
        let _a0 = _a0.as_pointer();
        std___generator_promise_int_refref_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn yield_value_4_int_void_void_class_std_allocator_enum_std_byte_(
        this: LvalueRef<Self>,
        __return: Ptr<std_generator_int__promise_type_Nested_std_generator_int__void__void__>,
        g: ParameterObject<
            std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__,
        >,
    ) {
        let g = g.as_pointer();
        let this = this.as_pointer();
        {
            std_generator_int__void__void_::constructor_2(
                field_ptr!(__return.clone(), generator),
                RvalueRef::bind((g.with(|__s| __s.range.clone())).clone()),
            );
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(__return.clone(), generator);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_generator_int__void__void_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_generator_int__void__void__,
    #[offset(0)]
    #[byte_size(8)]
    handle_: std_coroutine_handle_std_generator_int__void__void__promise_type_,
}
impl Upcast<std_ranges_view_interface_std_generator_int__void__void__>
    for std_generator_int__void__void_
{
    fn upcast(
        __p: Ptr<std_generator_int__void__void_>,
    ) -> Ptr<std_ranges_view_interface_std_generator_int__void__void__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_generator_int__void__void_>
    for std_ranges_view_interface_std_generator_int__void__void__
{
    fn downcast(
        __p: Ptr<std_ranges_view_interface_std_generator_int__void__void__>,
    ) -> Ptr<std_generator_int__void__void_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_generator_int__void__void_>(offset_of_field!(
                std_generator_int__void__void_,
                __base
            ))
        })
    }
}
impl std_generator_int__void__void_ {
    pub fn constructor_2(this: Ptr<Self>, other: RvalueRef<std_generator_int__void__void_>) {
        let other = other.as_pointer();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_generator_int__void__void__>::default());
        field!(this, handle_).write({ temporary!(__tmp_13: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_13 = Rc::new(RefCell::new(<std_coroutine_handle_std_generator_int__void__void__promise_type_ >::default() ))); exchange_44 ( LvalueRef ::bind ( field_ptr!(other , handle_) ) , RvalueRef ::bind ( __tmp_13.as_pointer() ) , ) } ) } );
    }
    pub fn copy_assign(
        this: LvalueRef<Self>,
        other: ParameterObject<std_generator_int__void__void_>,
    ) -> LvalueRef<std_generator_int__void__void_> {
        let other = other.as_pointer();
        let this = this.as_pointer();
        swap(
            (field_ptr!(this, handle_)).bind_lvalue(),
            (field_ptr!(other, handle_)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn begin(this: LvalueRef<Self>, __return: Ptr<std_generator_int__Iterator>) {
        let this = this.as_pointer();
        ({
            std_coroutine_handle_std_generator_int__void__void__promise_type_::resume(
                LvalueRef::bind(field_ptr!(this, handle_)),
            )
        });
        std_generator_int__Iterator::constructor_1(
            __return.clone(),
            this.with(|__s| __s.handle_.clone()),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> std_default_sentinel_t {
        let this = this.const_cast();
        return default_sentinel_0.with(|rc| *rc.borrow());
    }
    pub fn handle(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_std_generator_int__void__void__promise_type_ {
        let this = this.const_cast();
        return this.with(|__s| __s.handle_.clone());
    }
    fn constructor_3(
        this: Ptr<Self>,
        mut handle: std_coroutine_handle_std_generator_int__void__void__promise_type_,
    ) {
        field!(this, __base)
            .write(<std_ranges_view_interface_std_generator_int__void__void__>::default());
        field!(this, handle_).write((handle).clone());
    }
}
impl Destructible for std_generator_int__void__void_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ({
            std_coroutine_handle_std_generator_int__void__void__promise_type_::to_bool(
                LvalueRef::bind(field_ptr!(this, handle_)),
            )
        }) {
            ({
                std_coroutine_handle_std_generator_int__void__void__promise_type_::destroy(
                    LvalueRef::bind(field_ptr!(this, handle_)),
                )
            });
        }
    }
}
impl MoveAssignable for std_generator_int__void__void_ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            std_generator_int__void__void_::constructor_2(RvalueRef::bind(src.as_pointer()))
        );
        std_generator_int__void__void_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
pub fn operator_eq_45(
    i: LvalueRef<Const<std_generator_std_basic_string_char___Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let i = i.const_cast();
    return ({
        std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::done ( LvalueRef::bind(field_ptr!(i , handle_) ) , )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
struct std_generator_std_basic_string_char___Iterator { #[offset(0)] #[byte_size(8)] handle_ : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ , }
impl std_generator_std_basic_string_char___Iterator {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut handle: std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_,
    ) {
        field!(this, handle_).write((handle).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> RvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return RvalueRef::bind(
            ({
                std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::value ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::promise ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) ).as_pointer() , __base) ) , )
            }),
        );
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_generator_std_basic_string_char___Iterator> {
        let this = this.as_pointer();
        ({
            std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::resume ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::promise ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) ).as_pointer() , __base) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_generator_std_basic_string_char___promise_type_Copy {
    #[offset(0)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl std_generator_std_basic_string_char___promise_type_Copy {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        handle : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let handle : Value<std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ >  = Rc::new(RefCell::new(handle)) ;
        ({
            std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::set_value ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::promise ( LvalueRef::bind(handle .as_pointer() ) , ) } ) ).as_pointer() , __base) ) , (field_ref!(this , value).as_pointer() ) , )
        });
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_generator_std_basic_string_char___promise_type_Copy>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_generator_std_basic_string_char___promise_type { #[offset(0)] #[byte_size(40)] pub __base : std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ , }
impl Upcast<std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_> for std_generator_std_basic_string_char___promise_type {  fn upcast(__p: Ptr< std_generator_std_basic_string_char___promise_type > ) -> Ptr< std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_generator_std_basic_string_char___promise_type> for std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ {  fn downcast(__p: Ptr< std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ > ) -> Ptr< std_generator_std_basic_string_char___promise_type >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_generator_std_basic_string_char___promise_type>(offset_of_field!(std_generator_std_basic_string_char___promise_type, __base))) } }
impl std_generator_std_basic_string_char___promise_type {
    pub fn get_return_object(
        this: LvalueRef<Self>,
        __return: Ptr< std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let handle : Value<std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ > = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_promise ( LvalueRef ::bind ( (this ).clone() ) , ) } ) )) ;
        ({
            std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::start ( LvalueRef::bind(field_ptr!(this , __base) ) , ( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(handle .as_pointer() ) , ) } ) , )
        });
        std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_::constructor_3(__return.clone(), { ((*handle.borrow()) ).clone()  }) ;
        return;
    }
    pub fn yield_value_2(this: LvalueRef<Self>, value: RvalueRef<Vec<i8>>) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::set_value ( LvalueRef::bind(field_ptr!(this , __base) ) , ((value ).clone()) , )
        });
        return <std_suspend_always>::default();
    }
    pub fn yield_value_3(
        this: LvalueRef<Self>,
        __return: Ptr<std_generator_std_basic_string_char___promise_type_Copy>,
        value: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.as_pointer();
        let value = value.const_cast();
        __return.write(std_generator_std_basic_string_char___promise_type_Copy {
            value: (*value.upgrade().deref()).clone(),
        });
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_generator_std_basic_string_char___promise_type>,
    ) {
        let _a0 = _a0.as_pointer();
        std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::constructor_3(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__ , #[offset(0)] #[byte_size(8)] handle_ : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ , }
impl Upcast<std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__> for std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ {  fn upcast(__p: Ptr< std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ > ) -> Ptr< std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_> for std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__ > ) -> Ptr< std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_>(offset_of_field!(std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_, __base))) } }
impl std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ {
    pub fn begin(
        this: LvalueRef<Self>,
        __return: Ptr<std_generator_std_basic_string_char___Iterator>,
    ) {
        let this = this.as_pointer();
        ({
            std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::resume ( LvalueRef::bind(field_ptr!(this , handle_) ) , )
        });
        std_generator_std_basic_string_char___Iterator::constructor_1(
            __return.clone(),
            this.with(|__s| __s.handle_.clone()),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> std_default_sentinel_t {
        let this = this.const_cast();
        return default_sentinel_0.with(|rc| *rc.borrow());
    }
    fn constructor_3(
        this: Ptr<Self>,
        mut handle: std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__ >::default() );
        field!(this, handle_).write((handle).clone());
    }
}
impl Destructible for std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::to_bool ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) { ( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::destroy ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) ;
} } }
pub fn operator_eq_46(
    i: LvalueRef<Const<std_generator_const_std_basic_string_char__ref__Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let i = i.const_cast();
    return ({
        std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::done ( LvalueRef::bind(field_ptr!(i , handle_) ) , )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
struct std_generator_const_std_basic_string_char__ref__Iterator { #[offset(0)] #[byte_size(8)] handle_ : std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ , }
impl std_generator_const_std_basic_string_char__ref__Iterator {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut handle: std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_,
    ) {
        field!(this, handle_).write((handle).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::value ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::promise ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) ).as_pointer() , __base) ) , )
            }),
        );
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_generator_const_std_basic_string_char__ref__Iterator> {
        let this = this.as_pointer();
        ({
            std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::resume ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::promise ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) ).as_pointer() , __base) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_generator_const_std_basic_string_char__ref__promise_type_Copy {
    #[offset(0)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl std_generator_const_std_basic_string_char__ref__promise_type_Copy {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_generator_const_std_basic_string_char__ref__promise_type_Copy>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, value)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_generator_const_std_basic_string_char__ref__promise_type { #[offset(0)] #[byte_size(40)] pub __base : std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , }
impl Upcast<std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std_generator_const_std_basic_string_char__ref__promise_type {  fn upcast(__p: Ptr< std_generator_const_std_basic_string_char__ref__promise_type > ) -> Ptr< std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_generator_const_std_basic_string_char__ref__promise_type> for std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn downcast(__p: Ptr< std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ) -> Ptr< std_generator_const_std_basic_string_char__ref__promise_type >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_generator_const_std_basic_string_char__ref__promise_type>(offset_of_field!(std_generator_const_std_basic_string_char__ref__promise_type, __base))) } }
impl std_generator_const_std_basic_string_char__ref__promise_type {
    pub fn get_return_object(
        this: LvalueRef<Self>,
        __return: Ptr< std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let handle : Value<std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ > = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::from_promise ( LvalueRef ::bind ( (this ).clone() ) , ) } ) )) ;
        ({
            std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::start ( LvalueRef::bind(field_ptr!(this , __base) ) , ( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(handle .as_pointer() ) , ) } ) , )
        });
        std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_::constructor_3(__return.clone(), { ((*handle.borrow()) ).clone()  }) ;
        return;
    }
    pub fn yield_value_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Vec<i8>>>,
    ) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::set_value ( LvalueRef::bind(field_ptr!(this , __base) ) , ((value ).clone()) , )
        });
        return <std_suspend_always>::default();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(field_ptr!(this, __base)) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_generator_const_std_basic_string_char__ref__promise_type>,
    ) {
        let _a0 = _a0.as_pointer();
        std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_3(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__ , #[offset(0)] #[byte_size(8)] handle_ : std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ , }
impl Upcast<std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__> for std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ {  fn upcast(__p: Ptr< std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ > ) -> Ptr< std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_> for std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__ {  fn downcast(__p: Ptr< std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__ > ) -> Ptr< std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_>(offset_of_field!(std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_, __base))) } }
impl std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ { pub fn begin ( this: LvalueRef<Self> , __return: Ptr< std_generator_const_std_basic_string_char__ref__Iterator > , ) { let this = this.as_pointer(); ( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::resume ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) ;
std_generator_const_std_basic_string_char__ref__Iterator::constructor_1(__return.clone(), this .with(|__s| __s . handle_ .clone()) ) ;
return ;
;
} pub fn end ( this: LvalueRef<Const<Self>> , ) -> std_default_sentinel_t { let this = this.const_cast(); return default_sentinel_0 .with(|rc| *rc.borrow()) ;
}  fn constructor_3(this: Ptr<Self>, mut handle: std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ , ) { field!(this, __base).write(<std_ranges_view_interface_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__ >::default() ); field!(this, handle_).write((handle ).clone() ); } }
impl Destructible for std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ { fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = this.as_pointer(); if ( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::to_bool ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) { ( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::destroy ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) ;
} } }
pub fn operator_eq_47(
    i: LvalueRef<Const<std_generator_int_ref__Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let i = i.const_cast();
    return ({
        std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::done(
            LvalueRef::bind(field_ptr!(i, handle_)),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
struct std_generator_int_ref__Iterator {
    #[offset(0)]
    #[byte_size(8)]
    handle_: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_,
}
impl std_generator_int_ref__Iterator {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut handle: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_,
    ) {
        field!(this, handle_).write((handle).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std___generator_promise_int_ref_::value ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) ).as_pointer() , __base) ) , )
            }),
        );
    }
    pub fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_generator_int_ref__Iterator> {
        let this = this.as_pointer();
        ({
            std___generator_promise_int_ref_::resume(LvalueRef::bind(field_ptr!(
                ({
                    std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::promise(
                        LvalueRef::bind(field_ptr!(this, handle_)),
                    )
                })
                .as_pointer(),
                __base
            )))
        });
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct std_generator_int_ref__promise_type_Copy {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_generator_int_ref__promise_type {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___generator_promise_int_ref_,
}
impl Upcast<std___generator_promise_int_ref_> for std_generator_int_ref__promise_type {
    fn upcast(
        __p: Ptr<std_generator_int_ref__promise_type>,
    ) -> Ptr<std___generator_promise_int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_generator_int_ref__promise_type> for std___generator_promise_int_ref_ {
    fn downcast(
        __p: Ptr<std___generator_promise_int_ref_>,
    ) -> Ptr<std_generator_int_ref__promise_type> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_generator_int_ref__promise_type>(offset_of_field!(
                std_generator_int_ref__promise_type,
                __base
            ))
        })
    }
}
impl std_generator_int_ref__promise_type {
    pub fn get_return_object(
        this: LvalueRef<Self>,
        __return: Ptr<std_generator_int_ref__void__void_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let handle: Value<std_coroutine_handle_std_generator_int_ref__void__void__promise_type_> =
            Rc::new(RefCell::new(
                ({
                    std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::from_promise ( LvalueRef ::bind ( (this ).clone() ) , )
                }),
            ));
        ({
            std___generator_promise_int_ref_::start(
                LvalueRef::bind(field_ptr!(this, __base)),
                ({
                    std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(handle .as_pointer() ) , )
                }),
            )
        });
        std_generator_int_ref__void__void_::constructor_3(__return.clone(), {
            (*handle.borrow()).clone()
        });
        return;
    }
    pub fn yield_value_2(this: LvalueRef<Self>, value: LvalueRef<i32>) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std___generator_promise_int_ref_::set_value(
                LvalueRef::bind(field_ptr!(this, __base)),
                ((value).clone()),
            )
        });
        return <std_suspend_always>::default();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___generator_promise_int_ref_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_generator_int_ref__promise_type>) {
        let _a0 = _a0.as_pointer();
        std___generator_promise_int_ref_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_generator_int_ref__void__void_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_generator_int_ref__void__void__,
    #[offset(0)]
    #[byte_size(8)]
    handle_: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_,
}
impl Upcast<std_ranges_view_interface_std_generator_int_ref__void__void__>
    for std_generator_int_ref__void__void_
{
    fn upcast(
        __p: Ptr<std_generator_int_ref__void__void_>,
    ) -> Ptr<std_ranges_view_interface_std_generator_int_ref__void__void__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_generator_int_ref__void__void_>
    for std_ranges_view_interface_std_generator_int_ref__void__void__
{
    fn downcast(
        __p: Ptr<std_ranges_view_interface_std_generator_int_ref__void__void__>,
    ) -> Ptr<std_generator_int_ref__void__void_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_generator_int_ref__void__void_>(offset_of_field!(
                std_generator_int_ref__void__void_,
                __base
            ))
        })
    }
}
impl std_generator_int_ref__void__void_ {
    pub fn begin(this: LvalueRef<Self>, __return: Ptr<std_generator_int_ref__Iterator>) {
        let this = this.as_pointer();
        ({
            std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::resume(
                LvalueRef::bind(field_ptr!(this, handle_)),
            )
        });
        std_generator_int_ref__Iterator::constructor_1(
            __return.clone(),
            this.with(|__s| __s.handle_.clone()),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> std_default_sentinel_t {
        let this = this.const_cast();
        return default_sentinel_0.with(|rc| *rc.borrow());
    }
    fn constructor_3(
        this: Ptr<Self>,
        mut handle: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_,
    ) {
        field!(this, __base)
            .write(<std_ranges_view_interface_std_generator_int_ref__void__void__>::default());
        field!(this, handle_).write((handle).clone());
    }
}
impl Destructible for std_generator_int_ref__void__void_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ({
            std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::to_bool(
                LvalueRef::bind(field_ptr!(this, handle_)),
            )
        }) {
            ({
                std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::destroy(
                    LvalueRef::bind(field_ptr!(this, handle_)),
                )
            });
        }
    }
}
pub fn operator_eq_48(
    i: LvalueRef<Const<std_generator_const_int_ref__Iterator>>,
    mut _a1: std_default_sentinel_t,
) -> bool {
    let i = i.const_cast();
    return ({
        std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::done(
            LvalueRef::bind(field_ptr!(i, handle_)),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
struct std_generator_const_int_ref__Iterator {
    #[offset(0)]
    #[byte_size(8)]
    handle_: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
}
impl std_generator_const_int_ref__Iterator {
    pub fn constructor_1(
        this: Ptr<Self>,
        mut handle: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
    ) {
        field!(this, handle_).write((handle).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std___generator_promise_const_int_ref_::value ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) ).as_pointer() , __base) ) , )
            }),
        );
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_generator_const_int_ref__Iterator> {
        let this = this.as_pointer();
        ({
            std___generator_promise_const_int_ref_::resume ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(field_ptr!(this , handle_) ) , ) } ) ).as_pointer() , __base) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct std_generator_const_int_ref__promise_type_Copy {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__
{
    #[offset(0)]
    #[byte_size(8)]
    pub generator: std_generator_const_int_ref__int__void_,
}
impl std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        handle: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_pointer();
        let handle: Value<
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
        > = Rc::new(RefCell::new(handle));
        let nested: Value<
            std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
        > = Rc::new(RefCell::new(
            ({
                std_generator_const_int_ref__int__void_::handle(LvalueRef::bind(field_ptr!(
                    this, generator
                )))
            }),
        ));
        ({
            std___generator_promise_const_int_ref_::nest ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::promise ( LvalueRef::bind(nested .as_pointer() ) , ) } ) ).as_pointer() , __base) ) , ( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(handle .as_pointer() ) , ) } ) , ( { std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(nested .as_pointer() ) , ) } ) , ( { std___generator_promise_const_int_ref_::root ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(handle .as_pointer() ) , ) } ) ).as_pointer() , __base) ) , ) } ) , )
        });
        return ({
            std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(nested .as_pointer() ) , )
        });
    }
    pub fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_14: Value<std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std___generator_promise_const_int_ref_::rethrow ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::promise ( LvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(( { std_generator_const_int_ref__int__void_::handle ( LvalueRef::bind(field_ptr!(this , generator) ) , ) } ) )))) , ) } ) ).as_pointer() , __base) ) , )
            })
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ >,
    ) {
        let _a0 = _a0.as_pointer();
        std_generator_const_int_ref__int__void_::constructor_2(
            field_ptr!(this, generator),
            RvalueRef::bind(field_ptr!(_a0, generator)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, generator)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__
{
    #[offset(0)]
    #[byte_size(8)]
    pub generator: std_generator_const_int_ref__void__void_,
}
impl std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_suspend(
        this: LvalueRef<Self>,
        handle: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let this = this.as_pointer();
        let handle: Value<
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
        > = Rc::new(RefCell::new(handle));
        let nested: Value<
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
        > = Rc::new(RefCell::new(
            ({
                std_generator_const_int_ref__void__void_::handle(LvalueRef::bind(field_ptr!(
                    this, generator
                )))
            }),
        ));
        ({
            std___generator_promise_const_int_ref_::nest ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(nested .as_pointer() ) , ) } ) ).as_pointer() , __base) ) , ( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(handle .as_pointer() ) , ) } ) , ( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(nested .as_pointer() ) , ) } ) , ( { std___generator_promise_const_int_ref_::root ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(handle .as_pointer() ) , ) } ) ).as_pointer() , __base) ) , ) } ) , )
        });
        return ({
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(nested .as_pointer() ) , )
        });
    }
    pub fn await_resume(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_15: Value<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std___generator_promise_const_int_ref_::rethrow ( LvalueRef::bind(field_ptr!((( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(( { std_generator_const_int_ref__void__void_::handle ( LvalueRef::bind(field_ptr!(this , generator) ) , ) } ) )))) , ) } ) ).as_pointer() , __base) ) , )
            })
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ >,
    ) {
        let _a0 = _a0.as_pointer();
        std_generator_const_int_ref__void__void_::constructor_2(
            field_ptr!(this, generator),
            RvalueRef::bind(field_ptr!(_a0, generator)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, generator)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_generator_const_int_ref__promise_type {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___generator_promise_const_int_ref_,
}
impl Upcast<std___generator_promise_const_int_ref_> for std_generator_const_int_ref__promise_type {
    fn upcast(
        __p: Ptr<std_generator_const_int_ref__promise_type>,
    ) -> Ptr<std___generator_promise_const_int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_generator_const_int_ref__promise_type>
    for std___generator_promise_const_int_ref_
{
    fn downcast(
        __p: Ptr<std___generator_promise_const_int_ref_>,
    ) -> Ptr<std_generator_const_int_ref__promise_type> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_generator_const_int_ref__promise_type>(offset_of_field!(
                std_generator_const_int_ref__promise_type,
                __base
            ))
        })
    }
}
impl std_generator_const_int_ref__promise_type {
    pub fn get_return_object(
        this: LvalueRef<Self>,
        __return: Ptr<std_generator_const_int_ref__void__void_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let handle: Value<
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
        > = Rc::new(RefCell::new(
            ({
                std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_promise ( LvalueRef ::bind ( (this ).clone() ) , )
            }),
        ));
        ({
            std___generator_promise_const_int_ref_::start(
                LvalueRef::bind(field_ptr!(this, __base)),
                ({
                    std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(handle .as_pointer() ) , )
                }),
            )
        });
        std_generator_const_int_ref__void__void_::constructor_3(__return.clone(), {
            (*handle.borrow()).clone()
        });
        return;
    }
    pub fn yield_value_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std___generator_promise_const_int_ref_::set_value(
                LvalueRef::bind(field_ptr!(this, __base)),
                ((value).clone()),
            )
        });
        return <std_suspend_always>::default();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___generator_promise_const_int_ref_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_generator_const_int_ref__promise_type>,
    ) {
        let _a0 = _a0.as_pointer();
        std___generator_promise_const_int_ref_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn yield_value_4_const_int_ref_void_void_class_std_allocator_enum_std_byte_(
        this: LvalueRef<Self>,
        __return: Ptr< std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ >,
        g : ParameterObject<std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__ >,
    ) {
        let g = g.as_pointer();
        let this = this.as_pointer();
        {
            std_generator_const_int_ref__void__void_::constructor_2(
                field_ptr!(__return.clone(), generator),
                RvalueRef::bind((g.with(|__s| __s.range.clone())).clone()),
            );
            let _unwind = ::libcc2rs::UnwindGuard::new({
                let __field = field_ptr!(__return.clone(), generator);
                move || {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                }
            });
        };
        return;
    }
    pub fn yield_value_6_class_std_vector_int__ref_class_std_allocator_enum_std_byte_(
        this: LvalueRef<Self>,
        __return: Ptr< std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ >,
        r : ParameterObject<std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ >,
    ) {
        let r = r.as_pointer();
        let this = this.as_pointer();
        {
            temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                ({
                    temporary!(
                        __tmp_16,
                        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
                            LvalueRef::bind(begin_6.with(|v| v.as_pointer())),
                            __tmp_16.as_pointer(),
                            LvalueRef::bind((r.with(|__s| __s.range.clone())).clone()),
                        )
                    );
                    temporary!(
                        __tmp_17,
                        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
                            LvalueRef::bind(end_7.with(|v| v.as_pointer())),
                            __tmp_17.as_pointer(),
                            LvalueRef::bind((r.with(|__s| __s.range.clone())).clone()),
                        )
                    );
                    std_generator_const_int_ref__promise_type::elements_8_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( field_ptr!(__return.clone(), generator) , ParameterObject::bind(__tmp_16.as_pointer()) , ParameterObject::bind(__tmp_17.as_pointer()) , )
                });
                let _unwind = ::libcc2rs::UnwindGuard::new({
                    let __field = field_ptr!(__return.clone(), generator);
                    move || {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__field.offset(0)));
                    }
                });
            }
        };
        return;
    }
    fn elements_8_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        __return: Ptr<std_generator_const_int_ref__int__void_>,
        i: ParameterObject<RandomAccessIterator<i32>>,
        s: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let i = i.as_pointer();
        let s = s.as_pointer();
        let i = {
            let __p = Ptr::alloc(<RandomAccessIterator<i32> as ZeroInitialization>::zero_init());
            Constructor::construct((__p.clone()), (((i).clone()).bind_rvalue(),));
            __p
        };
        let s = {
            let __p = Ptr::alloc(<RandomAccessIterator<i32> as ZeroInitialization>::zero_init());
            Constructor::construct((__p.clone()), (((s).clone()).bind_rvalue(),));
            __p
        };
        let __promise = {
            let __p = Ptr::alloc(
                <std_generator_const_int_ref__int__promise_type as ZeroInitialization>::zero_init(),
            );
            std_generator_const_int_ref__int__promise_type::constructor_1(__p.clone());
            __p
        };
        let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
        ({
            std_generator_const_int_ref__int__promise_type::get_return_object(
                LvalueRef::bind((__promise).clone()),
                __return.clone(),
            )
        });
        ::libcc2rs::coroutine::start(&__frame, {
            let __frame = __frame.clone();
            async move {
                {
                    let _owned_s = ::libcc2rs::coroutine::OnDrop::new({
                        let s = s.clone();
                        move || {
                            s.delete();
                        }
                    });
                    let _owned_i = ::libcc2rs::coroutine::OnDrop::new({
                        let i = i.clone();
                        move || {
                            i.delete();
                        }
                    });
                    let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                        let __promise = __promise.clone();
                        move || {
                            {
                                let __p = __promise;
                                if !__p.is_null() {
                                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                                        __p.clone(),
                                    ));
                                    __p.delete();
                                }
                            };
                        }
                    });
                    {
                        temporary!(__tmp_18: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_0: Ptr<std_suspend_always> = temporary!(
                                __tmp_18 = Rc::new(RefCell::new(
                                    ({
                                        std___generator_promise_const_int_ref_::initial_suspend(
                                            LvalueRef::bind(field_ptr!(__promise, __base)),
                                        )
                                    })
                                ))
                            );
                            if !({
                                std_suspend_always::await_ready(LvalueRef::bind(
                                    (__awaiter_0).clone(),
                                ))
                            }) {
                                let __await_suspend = {
                                    let __awaiter_0 = __awaiter_0.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        {
                                            temporary!(__tmp_19: Value<std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            ({
                                                std_suspend_always::await_suspend(
                                                    LvalueRef::bind((__awaiter_0).clone()),
                                                    ({
                                                        std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_19 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                    }),
                                                )
                                            })
                                        };
                                        ::libcc2rs::coroutine::Resumption::Suspend
                                    }
                                };
                                ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                            }
                            ({
                                std_suspend_always::await_resume(LvalueRef::bind(
                                    (__awaiter_0).clone(),
                                ))
                            })
                        }
                    };
                    let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { 'loop_: while NotEqualComparable::is_not_equal(((i ).clone()).bind_lvalue_const(), ((s ).clone()).bind_lvalue_const()) { 'for_body: { { temporary!(__tmp_20: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_1: Ptr< std_suspend_always >  = temporary!(__tmp_20 = Rc::new(RefCell::new(( { std_generator_const_int_ref__int__promise_type::yield_value_2 ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( (Indirection::indirection(((i ).clone()).bind_lvalue_const())).as_pointer() ) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_1 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_1 = __awaiter_1.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_21: Value<std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_1 ).clone()) , ( { std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_21 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_1 ).clone()) , ) } ) } } ;
} PrefixIncrement::prefix_increment(((i ).clone()).bind_lvalue()).as_pointer() ;
} } ( { std___generator_promise_const_int_ref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                    if let Err(__caught) = __result {
                        ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                            ({
                                std___generator_promise_const_int_ref_::unhandled_exception(
                                    LvalueRef::bind(field_ptr!(__promise, __base)),
                                )
                            });
                        })
                        .await;
                    }
                    {
                        temporary!(__tmp_22: Value<std___generator_promise_const_int_ref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            let __awaiter_2: Ptr<std___generator_promise_const_int_ref__Final> = temporary!(
                                __tmp_22 = Rc::new(RefCell::new(
                                    ({
                                        std___generator_promise_const_int_ref_::final_suspend(
                                            LvalueRef::bind(field_ptr!(__promise, __base)),
                                        )
                                    })
                                ))
                            );
                            if !({
                                std___generator_promise_const_int_ref__Final::await_ready(
                                    LvalueRef::bind((__awaiter_2).clone()),
                                )
                            }) {
                                let __await_suspend = {
                                    let __awaiter_2 = __awaiter_2.clone();
                                    let __frame = __frame.clone();
                                    move || {
                                        ::libcc2rs::coroutine::Resumption::Transfer({
                                            temporary!(__tmp_23: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                            ({
                                                std_coroutine_handle_void_::address(
                                                    LvalueRef::bind(temporary!(
                                                        __tmp_23 = Rc::new(RefCell::new(
                                                            ({
                                                                std___generator_promise_const_int_ref__Final::await_suspend_2_struct_std_generator_const_int_ref__int__promise_type ( LvalueRef::bind((__awaiter_2 ).clone()) , ( { std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                            })
                                                        ))
                                                    )),
                                                )
                                            })
                                        })
                                    }
                                };
                                ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend)
                                    .await;
                            }
                            ({
                                std___generator_promise_const_int_ref__Final::await_resume(
                                    LvalueRef::bind((__awaiter_2).clone()),
                                )
                            })
                        }
                    };
                }
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_generator_const_int_ref__void__void_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_generator_const_int_ref__void__void__,
    #[offset(0)]
    #[byte_size(8)]
    handle_: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
}
impl Upcast<std_ranges_view_interface_std_generator_const_int_ref__void__void__>
    for std_generator_const_int_ref__void__void_
{
    fn upcast(
        __p: Ptr<std_generator_const_int_ref__void__void_>,
    ) -> Ptr<std_ranges_view_interface_std_generator_const_int_ref__void__void__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_generator_const_int_ref__void__void_>
    for std_ranges_view_interface_std_generator_const_int_ref__void__void__
{
    fn downcast(
        __p: Ptr<std_ranges_view_interface_std_generator_const_int_ref__void__void__>,
    ) -> Ptr<std_generator_const_int_ref__void__void_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_generator_const_int_ref__void__void_>(offset_of_field!(
                std_generator_const_int_ref__void__void_,
                __base
            ))
        })
    }
}
impl std_generator_const_int_ref__void__void_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        other: RvalueRef<std_generator_const_int_ref__void__void_>,
    ) {
        let other = other.as_pointer();
        field!(this, __base).write(
            <std_ranges_view_interface_std_generator_const_int_ref__void__void__>::default(),
        );
        field!(this, handle_).write({ temporary!(__tmp_24: Value<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_24 = Rc::new(RefCell::new(<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ >::default() ))); exchange_49 ( LvalueRef ::bind ( field_ptr!(other , handle_) ) , RvalueRef ::bind ( __tmp_24.as_pointer() ) , ) } ) } );
    }
    pub fn copy_assign(
        this: LvalueRef<Self>,
        other: ParameterObject<std_generator_const_int_ref__void__void_>,
    ) -> LvalueRef<std_generator_const_int_ref__void__void_> {
        let other = other.as_pointer();
        let this = this.as_pointer();
        swap(
            (field_ptr!(this, handle_)).bind_lvalue(),
            (field_ptr!(other, handle_)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn begin(this: LvalueRef<Self>, __return: Ptr<std_generator_const_int_ref__Iterator>) {
        let this = this.as_pointer();
        ({
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::resume(
                LvalueRef::bind(field_ptr!(this, handle_)),
            )
        });
        std_generator_const_int_ref__Iterator::constructor_1(
            __return.clone(),
            this.with(|__s| __s.handle_.clone()),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> std_default_sentinel_t {
        let this = this.const_cast();
        return default_sentinel_0.with(|rc| *rc.borrow());
    }
    pub fn handle(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
        let this = this.const_cast();
        return this.with(|__s| __s.handle_.clone());
    }
    fn constructor_3(
        this: Ptr<Self>,
        mut handle: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
    ) {
        field!(this, __base).write(
            <std_ranges_view_interface_std_generator_const_int_ref__void__void__>::default(),
        );
        field!(this, handle_).write((handle).clone());
    }
}
impl Destructible for std_generator_const_int_ref__void__void_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ({
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_bool(
                LvalueRef::bind(field_ptr!(this, handle_)),
            )
        }) {
            ({
                std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::destroy(
                    LvalueRef::bind(field_ptr!(this, handle_)),
                )
            });
        }
    }
}
impl MoveAssignable for std_generator_const_int_ref__void__void_ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            std_generator_const_int_ref__void__void_::constructor_2(RvalueRef::bind(
                src.as_pointer()
            ))
        );
        std_generator_const_int_ref__void__void_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
struct std_generator_const_int_ref__int__Iterator {
    #[offset(0)]
    #[byte_size(8)]
    handle_: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
}
impl std_generator_const_int_ref__int__Iterator {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct std_generator_const_int_ref__int__promise_type_Copy {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std_generator_const_int_ref__int__promise_type {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: std___generator_promise_const_int_ref_,
}
impl Upcast<std___generator_promise_const_int_ref_>
    for std_generator_const_int_ref__int__promise_type
{
    fn upcast(
        __p: Ptr<std_generator_const_int_ref__int__promise_type>,
    ) -> Ptr<std___generator_promise_const_int_ref_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_generator_const_int_ref__int__promise_type>
    for std___generator_promise_const_int_ref_
{
    fn downcast(
        __p: Ptr<std___generator_promise_const_int_ref_>,
    ) -> Ptr<std_generator_const_int_ref__int__promise_type> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_generator_const_int_ref__int__promise_type>(offset_of_field!(
                std_generator_const_int_ref__int__promise_type,
                __base
            ))
        })
    }
}
impl std_generator_const_int_ref__int__promise_type {
    pub fn get_return_object(
        this: LvalueRef<Self>,
        __return: Ptr<std_generator_const_int_ref__int__void_>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let handle: Value<
            std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
        > = Rc::new(RefCell::new(
            ({
                std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::from_promise ( LvalueRef ::bind ( (this ).clone() ) , )
            }),
        ));
        ({
            std___generator_promise_const_int_ref_::start(
                LvalueRef::bind(field_ptr!(this, __base)),
                ({
                    std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(handle .as_pointer() ) , )
                }),
            )
        });
        std_generator_const_int_ref__int__void_::constructor_3(__return.clone(), {
            (*handle.borrow()).clone()
        });
        return;
    }
    pub fn yield_value_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> std_suspend_always {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std___generator_promise_const_int_ref_::set_value(
                LvalueRef::bind(field_ptr!(this, __base)),
                ((value).clone()),
            )
        });
        return <std_suspend_always>::default();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std___generator_promise_const_int_ref_::constructor_1(field_ptr!(this, __base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: RvalueRef<std_generator_const_int_ref__int__promise_type>,
    ) {
        let _a0 = _a0.as_pointer();
        std___generator_promise_const_int_ref_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, __base)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_generator_const_int_ref__int__void_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_generator_const_int_ref__int__void__,
    #[offset(0)]
    #[byte_size(8)]
    handle_: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
}
impl Upcast<std_ranges_view_interface_std_generator_const_int_ref__int__void__>
    for std_generator_const_int_ref__int__void_
{
    fn upcast(
        __p: Ptr<std_generator_const_int_ref__int__void_>,
    ) -> Ptr<std_ranges_view_interface_std_generator_const_int_ref__int__void__> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std_generator_const_int_ref__int__void_>
    for std_ranges_view_interface_std_generator_const_int_ref__int__void__
{
    fn downcast(
        __p: Ptr<std_ranges_view_interface_std_generator_const_int_ref__int__void__>,
    ) -> Ptr<std_generator_const_int_ref__int__void_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std_generator_const_int_ref__int__void_>(offset_of_field!(
                std_generator_const_int_ref__int__void_,
                __base
            ))
        })
    }
}
impl std_generator_const_int_ref__int__void_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        other: RvalueRef<std_generator_const_int_ref__int__void_>,
    ) {
        let other = other.as_pointer();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_generator_const_int_ref__int__void__>::default());
        field!(this, handle_).write({ temporary!(__tmp_25: Value<std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_25 = Rc::new(RefCell::new(<std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ >::default() ))); exchange_50 ( LvalueRef ::bind ( field_ptr!(other , handle_) ) , RvalueRef ::bind ( __tmp_25.as_pointer() ) , ) } ) } );
    }
    pub fn copy_assign(
        this: LvalueRef<Self>,
        other: ParameterObject<std_generator_const_int_ref__int__void_>,
    ) -> LvalueRef<std_generator_const_int_ref__int__void_> {
        let other = other.as_pointer();
        let this = this.as_pointer();
        swap(
            (field_ptr!(this, handle_)).bind_lvalue(),
            (field_ptr!(other, handle_)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn handle(
        this: LvalueRef<Const<Self>>,
    ) -> std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
        let this = this.const_cast();
        return this.with(|__s| __s.handle_.clone());
    }
    fn constructor_3(
        this: Ptr<Self>,
        mut handle: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
    ) {
        field!(this, __base)
            .write(<std_ranges_view_interface_std_generator_const_int_ref__int__void__>::default());
        field!(this, handle_).write((handle).clone());
    }
}
impl Destructible for std_generator_const_int_ref__int__void_ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if ({
            std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::to_bool(
                LvalueRef::bind(field_ptr!(this, handle_)),
            )
        }) {
            ({
                std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::destroy(
                    LvalueRef::bind(field_ptr!(this, handle_)),
                )
            });
        }
    }
}
impl MoveAssignable for std_generator_const_int_ref__int__void_ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            std_generator_const_int_ref__int__void_::constructor_2(RvalueRef::bind(
                src.as_pointer()
            ))
        );
        std_generator_const_int_ref__int__void_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___generator_promise_int_refref__Final {}
impl std___generator_promise_int_refref__Final {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn await_suspend_2_struct_std_generator_int__promise_type(
        this: LvalueRef<Const<Self>>,
        handle: std_coroutine_handle_std_generator_int__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let handle: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_> =
            Rc::new(RefCell::new(handle));
        let promise: Ptr<std___generator_promise_int_refref_> = field_ptr!(
            ({
                std_coroutine_handle_std_generator_int__void__void__promise_type_::promise(
                    LvalueRef::bind(handle.as_pointer()),
                )
            })
            .as_pointer(),
            __base
        );
        if !({ std_coroutine_handle_void_::to_bool(LvalueRef::bind(field_ptr!(promise, parent_))) })
        {
            return {
                temporary!(__tmp_26: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                        LvalueRef::bind(temporary!(
                            __tmp_26 = Rc::new(RefCell::new(({ noop_coroutine_20() })))
                        )),
                    )
                })
            };
        }
        field!(promise.with(|__s| __s.root_.clone()), top_)
            .write(promise.with(|__s| __s.parent_.clone()));
        return promise.with(|__s| __s.parent_.clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___generator_promise_int_refref_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    root_: Ptr<std___generator_promise_int_refref_>,
    #[offset(16)]
    #[byte_size(8)]
    top_: std_coroutine_handle_void_,
    #[offset(24)]
    #[byte_size(8)]
    parent_: std_coroutine_handle_void_,
    #[offset(32)]
    #[byte_size(8)]
    exception_: ExceptionPtr,
}
impl std___generator_promise_int_refref_ {
    pub fn initial_suspend(this: LvalueRef<Const<Self>>) -> std_suspend_always {
        let this = this.const_cast();
        return <std_suspend_always>::default();
    }
    pub fn final_suspend(
        this: LvalueRef<Const<Self>>,
    ) -> std___generator_promise_int_refref__Final {
        let this = this.const_cast();
        return <std___generator_promise_int_refref__Final>::default();
    }
    pub fn return_void(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({ std_coroutine_handle_void_::to_bool(LvalueRef::bind(field_ptr!(this, parent_))) }) {
            ::libcc2rs::rethrow();
        }
        let __rhs = libcc2rs::current_exception();
        field!(this, exception_).write(__rhs);
    }
    pub fn start(this: LvalueRef<Self>, mut handle: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        field!(this, top_).write((handle).clone());
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        ({ std_coroutine_handle_void_::resume(LvalueRef::bind(field_ptr!(this, top_))) });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn nest(
        this: LvalueRef<Self>,
        mut parent: std_coroutine_handle_void_,
        mut handle: std_coroutine_handle_void_,
        mut root: Ptr<std___generator_promise_int_refref_>,
    ) {
        let this = this.as_pointer();
        field!(this, parent_).write((parent).clone());
        field!(this, root_).write((root).clone());
        field!(root, top_).write((handle).clone());
    }
    pub fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if !((*this.upgrade().deref()).exception_).is_null() {
            libcc2rs::rethrow_exception((this.with(|__s| __s.exception_.clone())));
        }
    }
    pub fn root(this: LvalueRef<Self>) -> Ptr<std___generator_promise_int_refref_> {
        let this = this.as_pointer();
        return if !(this.with(|__s| __s.root_.clone())).is_null() {
            this.with(|__s| __s.root_.clone())
        } else {
            (this).clone()
        };
    }
    pub fn set_value(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        field!(
            ({ std___generator_promise_int_refref_::root(LvalueRef::bind(this.clone()),) }),
            value_
        )
        .write((value).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___generator_promise_int_refref_>) {
        let _a0 = _a0.as_pointer();
        field!(this, value_).write({ (*_a0.upgrade().deref()).value_.clone() });
        field!(this, root_).write({ (*_a0.upgrade().deref()).root_.clone() });
        field!(this, top_).write({ (*_a0.upgrade().deref()).top_.clone() });
        field!(this, parent_).write({ (*_a0.upgrade().deref()).parent_.clone() });
        field!(this, exception_)
            .write(field!(_a0, exception_).with_mut(|__b0| ::std::mem::take(__b0)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value_).write(Ptr::<i32>::null());
        field!(this, root_).write(Ptr::<std___generator_promise_int_refref_>::null());
        field!(this, top_).write(<std_coroutine_handle_void_>::default());
        field!(this, parent_).write(<std_coroutine_handle_void_>::default());
        field!(this, exception_).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___generator_promise_std_basic_string_char__refref__Final {}
impl std___generator_promise_std_basic_string_char__refref__Final {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn await_suspend_2_struct_std_generator_class_std_basic_string_char____promise_type(
        this: LvalueRef<Const<Self>>,
        handle : std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let handle : Value<std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ >  = Rc::new(RefCell::new(handle)) ;
        let promise : Ptr< std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ > = field_ptr!((( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::promise ( LvalueRef::bind(handle .as_pointer() ) , ) } ) ).as_pointer() , __base) ;
        if !({ std_coroutine_handle_void_::to_bool(LvalueRef::bind(field_ptr!(promise, parent_))) })
        {
            return {
                temporary!(__tmp_27: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                        LvalueRef::bind(temporary!(
                            __tmp_27 = Rc::new(RefCell::new(({ noop_coroutine_20() })))
                        )),
                    )
                })
            };
        }
        field!(promise.with(|__s| __s.root_.clone()), top_)
            .write(promise.with(|__s| __s.parent_.clone()));
        return promise.with(|__s| __s.parent_.clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ { #[offset(0)] #[byte_size(8)] value_ : Ptr< Vec<i8> > , #[offset(8)] #[byte_size(8)] root_ : Ptr< std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ > , #[offset(16)] #[byte_size(8)] top_ : std_coroutine_handle_void_ , #[offset(24)] #[byte_size(8)] parent_ : std_coroutine_handle_void_ , #[offset(32)] #[byte_size(8)] exception_ : ExceptionPtr , }
impl std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ { pub fn initial_suspend ( this: LvalueRef<Const<Self>> , ) -> std_suspend_always { let this = this.const_cast(); return <std_suspend_always >::default() ;
} pub fn final_suspend ( this: LvalueRef<Const<Self>> , ) -> std___generator_promise_std_basic_string_char__refref__Final { let this = this.const_cast(); return <std___generator_promise_std_basic_string_char__refref__Final >::default() ;
} pub fn return_void ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); } pub fn unhandled_exception ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( { std_coroutine_handle_void_::to_bool ( LvalueRef::bind(field_ptr!(this , parent_) ) , ) } ) ) { ::libcc2rs::rethrow() ;
} let __rhs = libcc2rs::current_exception() ;
field!(this , exception_) .write( __rhs ) ;
} pub fn start ( this: LvalueRef<Self> , mut handle : std_coroutine_handle_void_ , ) { let this = this.as_pointer(); field!(this , top_) .write( (handle ).clone() ) ;
} pub fn resume ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); ( { std_coroutine_handle_void_::resume ( LvalueRef::bind(field_ptr!(this , top_) ) , ) } ) ;
} pub fn value ( this: LvalueRef<Const<Self>> , ) -> Ptr< Vec<i8> > { let this = this.const_cast(); return this .with(|__s| __s . value_ .clone()) ;
} pub fn root ( this: LvalueRef<Self> , ) -> Ptr< std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ > { let this = this.as_pointer(); return if ! ( this .with(|__s| __s . root_ .clone()) ).is_null() { this .with(|__s| __s . root_ .clone()) } else { (this ).clone() } ;
} pub fn set_value ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); field!(( { std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::root ( LvalueRef::bind(this.clone()) , ) } ) , value_) .write( (value ).clone() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_ >, ) { let _a0 = _a0.as_pointer(); field!(this, value_).write({ (*_a0.upgrade().deref()) . value_ .clone() } ); field!(this, root_).write({ (*_a0.upgrade().deref()) . root_ .clone() } ); field!(this, top_).write({ (*_a0.upgrade().deref()) . top_ .clone() } ); field!(this, parent_).write({ (*_a0.upgrade().deref()) . parent_ .clone() } ); field!(this, exception_).write(field!(_a0, exception_).with_mut(|__b0| ::std::mem::take(__b0)) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, value_).write(Ptr::<Vec<i8>>::null() ); field!(this, root_).write(Ptr::<std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_>::null() ); field!(this, top_).write(<std_coroutine_handle_void_ >::default() ); field!(this, parent_).write(<std_coroutine_handle_void_ >::default() ); field!(this, exception_).write(ExceptionPtr::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___generator_promise_const_std_basic_string_char__ref__Final {}
impl std___generator_promise_const_std_basic_string_char__ref__Final {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn await_suspend_2_struct_std_generator_const_class_std_basic_string_char__ref__promise_type(
        this: LvalueRef<Const<Self>>,
        handle : std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let handle : Value<std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ >  = Rc::new(RefCell::new(handle)) ;
        let promise : Ptr< std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > = field_ptr!((( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::promise ( LvalueRef::bind(handle .as_pointer() ) , ) } ) ).as_pointer() , __base) ;
        if !({ std_coroutine_handle_void_::to_bool(LvalueRef::bind(field_ptr!(promise, parent_))) })
        {
            return {
                temporary!(__tmp_28: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                        LvalueRef::bind(temporary!(
                            __tmp_28 = Rc::new(RefCell::new(({ noop_coroutine_20() })))
                        )),
                    )
                })
            };
        }
        field!(promise.with(|__s| __s.root_.clone()), top_)
            .write(promise.with(|__s| __s.parent_.clone()));
        return promise.with(|__s| __s.parent_.clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { #[offset(0)] #[byte_size(8)] value_ : Ptr< Vec<i8> > , #[offset(8)] #[byte_size(8)] root_ : Ptr< std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > , #[offset(16)] #[byte_size(8)] top_ : std_coroutine_handle_void_ , #[offset(24)] #[byte_size(8)] parent_ : std_coroutine_handle_void_ , #[offset(32)] #[byte_size(8)] exception_ : ExceptionPtr , }
impl std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { pub fn initial_suspend ( this: LvalueRef<Const<Self>> , ) -> std_suspend_always { let this = this.const_cast(); return <std_suspend_always >::default() ;
} pub fn final_suspend ( this: LvalueRef<Const<Self>> , ) -> std___generator_promise_const_std_basic_string_char__ref__Final { let this = this.const_cast(); return <std___generator_promise_const_std_basic_string_char__ref__Final >::default() ;
} pub fn return_void ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); } pub fn unhandled_exception ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( { std_coroutine_handle_void_::to_bool ( LvalueRef::bind(field_ptr!(this , parent_) ) , ) } ) ) { ::libcc2rs::rethrow() ;
} let __rhs = libcc2rs::current_exception() ;
field!(this , exception_) .write( __rhs ) ;
} pub fn start ( this: LvalueRef<Self> , mut handle : std_coroutine_handle_void_ , ) { let this = this.as_pointer(); field!(this , top_) .write( (handle ).clone() ) ;
} pub fn resume ( this: LvalueRef<Const<Self>> , ) { let this = this.const_cast(); ( { std_coroutine_handle_void_::resume ( LvalueRef::bind(field_ptr!(this , top_) ) , ) } ) ;
} pub fn value ( this: LvalueRef<Const<Self>> , ) -> Ptr< Vec<i8> > { let this = this.const_cast(); return this .with(|__s| __s . value_ .clone()) ;
} pub fn root ( this: LvalueRef<Self> , ) -> Ptr< std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { let this = this.as_pointer(); return if ! ( this .with(|__s| __s . root_ .clone()) ).is_null() { this .with(|__s| __s . root_ .clone()) } else { (this ).clone() } ;
} pub fn set_value ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); field!(( { std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::root ( LvalueRef::bind(this.clone()) , ) } ) , value_) .write( (value ).clone() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >, ) { let _a0 = _a0.as_pointer(); field!(this, value_).write({ (*_a0.upgrade().deref()) . value_ .clone() } ); field!(this, root_).write({ (*_a0.upgrade().deref()) . root_ .clone() } ); field!(this, top_).write({ (*_a0.upgrade().deref()) . top_ .clone() } ); field!(this, parent_).write({ (*_a0.upgrade().deref()) . parent_ .clone() } ); field!(this, exception_).write(field!(_a0, exception_).with_mut(|__b0| ::std::mem::take(__b0)) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
 } }); } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, value_).write(Ptr::<Vec<i8>>::null() ); field!(this, root_).write(Ptr::<std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>::null() ); field!(this, top_).write(<std_coroutine_handle_void_ >::default() ); field!(this, parent_).write(<std_coroutine_handle_void_ >::default() ); field!(this, exception_).write(ExceptionPtr::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
 } }); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___generator_promise_int_ref__Final {}
impl std___generator_promise_int_ref__Final {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn await_suspend_2_struct_std_generator_int_ref__promise_type(
        this: LvalueRef<Const<Self>>,
        handle: std_coroutine_handle_std_generator_int_ref__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let handle: Value<std_coroutine_handle_std_generator_int_ref__void__void__promise_type_> =
            Rc::new(RefCell::new(handle));
        let promise: Ptr<std___generator_promise_int_ref_> = field_ptr!(
            ({
                std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::promise(
                    LvalueRef::bind(handle.as_pointer()),
                )
            })
            .as_pointer(),
            __base
        );
        if !({ std_coroutine_handle_void_::to_bool(LvalueRef::bind(field_ptr!(promise, parent_))) })
        {
            return {
                temporary!(__tmp_29: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                        LvalueRef::bind(temporary!(
                            __tmp_29 = Rc::new(RefCell::new(({ noop_coroutine_20() })))
                        )),
                    )
                })
            };
        }
        field!(promise.with(|__s| __s.root_.clone()), top_)
            .write(promise.with(|__s| __s.parent_.clone()));
        return promise.with(|__s| __s.parent_.clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___generator_promise_int_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    root_: Ptr<std___generator_promise_int_ref_>,
    #[offset(16)]
    #[byte_size(8)]
    top_: std_coroutine_handle_void_,
    #[offset(24)]
    #[byte_size(8)]
    parent_: std_coroutine_handle_void_,
    #[offset(32)]
    #[byte_size(8)]
    exception_: ExceptionPtr,
}
impl std___generator_promise_int_ref_ {
    pub fn initial_suspend(this: LvalueRef<Const<Self>>) -> std_suspend_always {
        let this = this.const_cast();
        return <std_suspend_always>::default();
    }
    pub fn final_suspend(this: LvalueRef<Const<Self>>) -> std___generator_promise_int_ref__Final {
        let this = this.const_cast();
        return <std___generator_promise_int_ref__Final>::default();
    }
    pub fn return_void(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({ std_coroutine_handle_void_::to_bool(LvalueRef::bind(field_ptr!(this, parent_))) }) {
            ::libcc2rs::rethrow();
        }
        let __rhs = libcc2rs::current_exception();
        field!(this, exception_).write(__rhs);
    }
    pub fn start(this: LvalueRef<Self>, mut handle: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        field!(this, top_).write((handle).clone());
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        ({ std_coroutine_handle_void_::resume(LvalueRef::bind(field_ptr!(this, top_))) });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn root(this: LvalueRef<Self>) -> Ptr<std___generator_promise_int_ref_> {
        let this = this.as_pointer();
        return if !(this.with(|__s| __s.root_.clone())).is_null() {
            this.with(|__s| __s.root_.clone())
        } else {
            (this).clone()
        };
    }
    pub fn set_value(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        field!(
            ({ std___generator_promise_int_ref_::root(LvalueRef::bind(this.clone()),) }),
            value_
        )
        .write((value).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___generator_promise_int_ref_>) {
        let _a0 = _a0.as_pointer();
        field!(this, value_).write({ (*_a0.upgrade().deref()).value_.clone() });
        field!(this, root_).write({ (*_a0.upgrade().deref()).root_.clone() });
        field!(this, top_).write({ (*_a0.upgrade().deref()).top_.clone() });
        field!(this, parent_).write({ (*_a0.upgrade().deref()).parent_.clone() });
        field!(this, exception_)
            .write(field!(_a0, exception_).with_mut(|__b0| ::std::mem::take(__b0)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value_).write(Ptr::<i32>::null());
        field!(this, root_).write(Ptr::<std___generator_promise_int_ref_>::null());
        field!(this, top_).write(<std_coroutine_handle_void_>::default());
        field!(this, parent_).write(<std_coroutine_handle_void_>::default());
        field!(this, exception_).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
            }
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___generator_promise_const_int_ref__Final {}
impl std___generator_promise_const_int_ref__Final {
    pub fn await_ready(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn await_resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn await_suspend_2_struct_std_generator_const_int_ref__promise_type(
        this: LvalueRef<Const<Self>>,
        handle: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let handle: Value<
            std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_,
        > = Rc::new(RefCell::new(handle));
        let promise : Ptr< std___generator_promise_const_int_ref_ > = field_ptr!((( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::promise ( LvalueRef::bind(handle .as_pointer() ) , ) } ) ).as_pointer() , __base) ;
        if !({ std_coroutine_handle_void_::to_bool(LvalueRef::bind(field_ptr!(promise, parent_))) })
        {
            return {
                temporary!(__tmp_30: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                        LvalueRef::bind(temporary!(
                            __tmp_30 = Rc::new(RefCell::new(({ noop_coroutine_20() })))
                        )),
                    )
                })
            };
        }
        field!(promise.with(|__s| __s.root_.clone()), top_)
            .write(promise.with(|__s| __s.parent_.clone()));
        return promise.with(|__s| __s.parent_.clone());
    }
    pub fn await_suspend_2_struct_std_generator_const_int_ref__int__promise_type(
        this: LvalueRef<Const<Self>>,
        handle: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
    ) -> std_coroutine_handle_void_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.const_cast();
        let handle: Value<
            std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_,
        > = Rc::new(RefCell::new(handle));
        let promise: Ptr<std___generator_promise_const_int_ref_> = field_ptr!(
            ({
                std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_::promise(
                    LvalueRef::bind(handle.as_pointer()),
                )
            })
            .as_pointer(),
            __base
        );
        if !({ std_coroutine_handle_void_::to_bool(LvalueRef::bind(field_ptr!(promise, parent_))) })
        {
            return {
                temporary!(__tmp_31: Value<std_coroutine_handle_std_noop_coroutine_promise_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_coroutine_handle_std_noop_coroutine_promise_::to_std_coroutine_handle_void_(
                        LvalueRef::bind(temporary!(
                            __tmp_31 = Rc::new(RefCell::new(({ noop_coroutine_20() })))
                        )),
                    )
                })
            };
        }
        field!(promise.with(|__s| __s.root_.clone()), top_)
            .write(promise.with(|__s| __s.parent_.clone()));
        return promise.with(|__s| __s.parent_.clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___generator_promise_const_int_ref_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    root_: Ptr<std___generator_promise_const_int_ref_>,
    #[offset(16)]
    #[byte_size(8)]
    top_: std_coroutine_handle_void_,
    #[offset(24)]
    #[byte_size(8)]
    parent_: std_coroutine_handle_void_,
    #[offset(32)]
    #[byte_size(8)]
    exception_: ExceptionPtr,
}
impl std___generator_promise_const_int_ref_ {
    pub fn initial_suspend(this: LvalueRef<Const<Self>>) -> std_suspend_always {
        let this = this.const_cast();
        return <std_suspend_always>::default();
    }
    pub fn final_suspend(
        this: LvalueRef<Const<Self>>,
    ) -> std___generator_promise_const_int_ref__Final {
        let this = this.const_cast();
        return <std___generator_promise_const_int_ref__Final>::default();
    }
    pub fn return_void(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
    }
    pub fn unhandled_exception(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !({ std_coroutine_handle_void_::to_bool(LvalueRef::bind(field_ptr!(this, parent_))) }) {
            ::libcc2rs::rethrow();
        }
        let __rhs = libcc2rs::current_exception();
        field!(this, exception_).write(__rhs);
    }
    pub fn start(this: LvalueRef<Self>, mut handle: std_coroutine_handle_void_) {
        let this = this.as_pointer();
        field!(this, top_).write((handle).clone());
    }
    pub fn resume(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        ({ std_coroutine_handle_void_::resume(LvalueRef::bind(field_ptr!(this, top_))) });
    }
    pub fn value(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.value_.clone());
    }
    pub fn nest(
        this: LvalueRef<Self>,
        mut parent: std_coroutine_handle_void_,
        mut handle: std_coroutine_handle_void_,
        mut root: Ptr<std___generator_promise_const_int_ref_>,
    ) {
        let this = this.as_pointer();
        field!(this, parent_).write((parent).clone());
        field!(this, root_).write((root).clone());
        field!(root, top_).write((handle).clone());
    }
    pub fn rethrow(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        if !((*this.upgrade().deref()).exception_).is_null() {
            libcc2rs::rethrow_exception((this.with(|__s| __s.exception_.clone())));
        }
    }
    pub fn root(this: LvalueRef<Self>) -> Ptr<std___generator_promise_const_int_ref_> {
        let this = this.as_pointer();
        return if !(this.with(|__s| __s.root_.clone())).is_null() {
            this.with(|__s| __s.root_.clone())
        } else {
            (this).clone()
        };
    }
    pub fn set_value(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        field!(
            ({ std___generator_promise_const_int_ref_::root(LvalueRef::bind(this.clone()),) }),
            value_
        )
        .write((value).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___generator_promise_const_int_ref_>) {
        let _a0 = _a0.as_pointer();
        field!(this, value_).write({ (*_a0.upgrade().deref()).value_.clone() });
        field!(this, root_).write({ (*_a0.upgrade().deref()).root_.clone() });
        field!(this, top_).write({ (*_a0.upgrade().deref()).top_.clone() });
        field!(this, parent_).write({ (*_a0.upgrade().deref()).parent_.clone() });
        field!(this, exception_)
            .write(field!(_a0, exception_).with_mut(|__b0| ::std::mem::take(__b0)));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
            }
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value_).write(Ptr::<i32>::null());
        field!(this, root_).write(Ptr::<std___generator_promise_const_int_ref_>::null());
        field!(this, top_).write(<std_coroutine_handle_void_>::default());
        field!(this, parent_).write(<std_coroutine_handle_void_>::default());
        field!(this, exception_).write(ExceptionPtr::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, exception_)));
            }
        });
    }
}
pub fn iota_51(__return: Ptr<std_generator_int__void__void_>, mut n: i32) {
    let __promise = {
        let __p = Ptr::alloc(<std_generator_int__promise_type as ZeroInitialization>::zero_init());
        std_generator_int__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        std_generator_int__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &n;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_32: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_3: Ptr<std_suspend_always> = temporary!(
                            __tmp_32 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_refref_::initial_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_3).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_3 = __awaiter_3.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_33: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_3).clone()),
                                                ({
                                                    std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_33 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_3).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { let i : Value<i32 > = Rc::new(RefCell::new(0 )) ;
;
;
'loop_: while ( (*i.borrow()) < n ) { 'for_body: { { temporary!(__tmp_34: Value<std_generator_int__promise_type_Copy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_4: Ptr< std_generator_int__promise_type_Copy >  = temporary!(__tmp_34 = Rc::new(RefCell::new(( { std_generator_int__promise_type::yield_value_3 ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( i .as_pointer() ) , ) } ) ))) ;if !(( { std_generator_int__promise_type_Copy::await_ready ( LvalueRef::bind((__awaiter_4 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_4 = __awaiter_4.clone();let __frame = __frame.clone(); move ||  { ( { std_generator_int__promise_type_Copy::await_suspend ( LvalueRef::bind((__awaiter_4 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , ) } ) ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_generator_int__promise_type_Copy::await_resume ( LvalueRef::bind((__awaiter_4 ).clone()) , ) } ) } } ;
} (*i.borrow_mut()) . prefix_inc () ;
} } } ( { std___generator_promise_int_refref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            std___generator_promise_int_refref_::unhandled_exception(
                                LvalueRef::bind(field_ptr!(__promise, __base)),
                            )
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_35: Value<std___generator_promise_int_refref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_5: Ptr<std___generator_promise_int_refref__Final> = temporary!(
                            __tmp_35 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_refref_::final_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std___generator_promise_int_refref__Final::await_ready(LvalueRef::bind(
                                (__awaiter_5).clone(),
                            ))
                        }) {
                            let __await_suspend = {
                                let __awaiter_5 = __awaiter_5.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_36: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_36 = Rc::new(RefCell::new(
                                                        ({
                                                            std___generator_promise_int_refref__Final::await_suspend_2_struct_std_generator_int__promise_type ( LvalueRef::bind((__awaiter_5 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std___generator_promise_int_refref__Final::await_resume(
                                LvalueRef::bind((__awaiter_5).clone()),
                            )
                        })
                    }
                };
            }
        }
    });
}
pub fn strs_52(
    __return: Ptr< std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ >,
) {
    let __promise = {
        let __p = Ptr::alloc(
            <std_generator_std_basic_string_char___promise_type as ZeroInitialization>::zero_init(),
        );
        std_generator_std_basic_string_char___promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        std_generator_std_basic_string_char___promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_37: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_6: Ptr<std_suspend_always> = temporary!(
                            __tmp_37 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::initial_suspend ( LvalueRef::bind(field_ptr!(__promise , __base) ) , )
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_6).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_6 = __awaiter_6.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_38: Value<std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_6).clone()),
                                                ({
                                                    std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_38 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind((__awaiter_6).clone()))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let s : Value<Vec<i8> > = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"l" ) ).to_c_bytes(); __bytes.push(0); __bytes} )) ;
;
let _dtor_s = DestroyGuard::new(&s) ;
;
{ temporary!(__tmp_39: Value<std_generator_std_basic_string_char___promise_type_Copy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_7: Ptr< std_generator_std_basic_string_char___promise_type_Copy >  = temporary!(__tmp_39, ( { std_generator_std_basic_string_char___promise_type::yield_value_3 ( LvalueRef::bind((__promise ).clone()) , __tmp_39.as_pointer() , LvalueRef ::bind ( s .as_pointer() ) , ) } ) ) ;if !(( { std_generator_std_basic_string_char___promise_type_Copy::await_ready ( LvalueRef::bind((__awaiter_7 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_7 = __awaiter_7.clone();let __frame = __frame.clone(); move ||  { ( { std_generator_std_basic_string_char___promise_type_Copy::await_suspend ( LvalueRef::bind((__awaiter_7 ).clone()) , ( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( __frame.clone() , ) } ) , ) } ) ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_generator_std_basic_string_char___promise_type_Copy::await_resume ( LvalueRef::bind((__awaiter_7 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_41: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_40: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_8: Ptr< std_suspend_always >  = temporary!(__tmp_40 = Rc::new(RefCell::new(( { temporary!(__tmp_41 = Rc::new(RefCell::new({let mut r = ({ ((*s.borrow()) ).clone() }); r.pop(); (Ptr::<i8 >::from_string_literal(b"r" ) ).with_c_str(|__s| r.extend_from_slice(__s)); r.push(0); r} ))); std_generator_std_basic_string_char___promise_type::yield_value_2 ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( __tmp_41.as_pointer() ) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_8 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_8 = __awaiter_8.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_42: Value<std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_8 ).clone()) , ( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_42 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_8 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_44: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_43: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_9: Ptr< std_suspend_always >  = temporary!(__tmp_43 = Rc::new(RefCell::new(( { temporary!(__tmp_44 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"lit" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_generator_std_basic_string_char___promise_type::yield_value_2 ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( __tmp_44.as_pointer() ) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_9 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_9 = __awaiter_9.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_45: Value<std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_9 ).clone()) , ( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_9 ).clone()) , ) } ) } } ;
{let mut __bytes = ((s .decay() ) ).to_c_u8_bytes(); __bytes.push(b'\n'); match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() { true => 0, false => -1, }} ;
} ( { std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, ||  { ( { std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::unhandled_exception ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
; }).await;
                }
                {
                    temporary!(__tmp_46: Value<std___generator_promise_std_basic_string_char__refref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_10: Ptr<
                            std___generator_promise_std_basic_string_char__refref__Final,
                        > = temporary!(
                            __tmp_46 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_std_basic_string_char__std_char_traits_char___std_allocator_char___refref_::final_suspend ( LvalueRef::bind(field_ptr!(__promise , __base) ) , )
                                })
                            ))
                        );
                        if !({
                            std___generator_promise_std_basic_string_char__refref__Final::await_ready ( LvalueRef::bind((__awaiter_10 ).clone()) , )
                        }) {
                            let __await_suspend = {
                                let __awaiter_10 = __awaiter_10.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_47: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_47 = Rc::new(RefCell::new(
                                                        ({
                                                            std___generator_promise_std_basic_string_char__refref__Final::await_suspend_2_struct_std_generator_class_std_basic_string_char____promise_type ( LvalueRef::bind((__awaiter_10 ).clone()) , ( { std_coroutine_handle_std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std___generator_promise_std_basic_string_char__refref__Final::await_resume ( LvalueRef::bind((__awaiter_10 ).clone()) , )
                        })
                    }
                };
            }
        }
    });
}
pub fn refs_53(
    __return: Ptr< std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ >,
    v: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) {
    let v = v.const_cast();
    let __promise = {
        let __p = Ptr::alloc(<std_generator_const_std_basic_string_char__ref__promise_type  as ZeroInitialization>::zero_init());
        std_generator_const_std_basic_string_char__ref__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        std_generator_const_std_basic_string_char__ref__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &v;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_48: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_11: Ptr<std_suspend_always> = temporary!(
                            __tmp_48 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::initial_suspend ( LvalueRef::bind(field_ptr!(__promise , __base) ) , )
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_11).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_11 = __awaiter_11.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_49: Value<std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_11).clone()),
                                                ({
                                                    std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_49 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_11).clone(),
                            ))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { ;
let __begin1 : Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )) ;
;
;
let __end1 : Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) ;
;
;
'loop_: for _ in Iterator::new( (__begin1 .as_pointer() ).bind_lvalue() , (__end1 .as_pointer() ).bind_lvalue_const() ) { let s : Ptr< Vec<i8> > = (Indirection::indirection((__begin1 .as_pointer() ).bind_lvalue_const())).const_cast() ;
;
;
{ temporary!(__tmp_50: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_12: Ptr< std_suspend_always >  = temporary!(__tmp_50 = Rc::new(RefCell::new(( { std_generator_const_std_basic_string_char__ref__promise_type::yield_value_2 ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( (s ).clone() ) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_12 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_12 = __awaiter_12.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_51: Value<std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_12 ).clone()) , ( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_12 ).clone()) , ) } ) } } ;
} } } ( { std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, ||  { ( { std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::unhandled_exception ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
; }).await;
                }
                {
                    temporary!(__tmp_52: Value<std___generator_promise_const_std_basic_string_char__ref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_13: Ptr<
                            std___generator_promise_const_std_basic_string_char__ref__Final,
                        > = temporary!(
                            __tmp_52 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::final_suspend ( LvalueRef::bind(field_ptr!(__promise , __base) ) , )
                                })
                            ))
                        );
                        if !({
                            std___generator_promise_const_std_basic_string_char__ref__Final::await_ready ( LvalueRef::bind((__awaiter_13 ).clone()) , )
                        }) {
                            let __await_suspend = {
                                let __awaiter_13 = __awaiter_13.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_53: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_53 = Rc::new(RefCell::new(
                                                        ({
                                                            std___generator_promise_const_std_basic_string_char__ref__Final::await_suspend_2_struct_std_generator_const_class_std_basic_string_char__ref__promise_type ( LvalueRef::bind((__awaiter_13 ).clone()) , ( { std_coroutine_handle_std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std___generator_promise_const_std_basic_string_char__ref__Final::await_resume ( LvalueRef::bind((__awaiter_13 ).clone()) , )
                        })
                    }
                };
            }
        }
    });
}
pub fn muts_54(__return: Ptr<std_generator_int_ref__void__void_>, v: LvalueRef<CxxVector<i32>>) {
    let v = v.as_pointer();
    let __promise = {
        let __p =
            Ptr::alloc(<std_generator_int_ref__promise_type as ZeroInitialization>::zero_init());
        std_generator_int_ref__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        std_generator_int_ref__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &v;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_54: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_14: Ptr<std_suspend_always> = temporary!(
                            __tmp_54 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_ref_::initial_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_14).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_14 = __awaiter_14.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_55: Value<std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_14).clone()),
                                                ({
                                                    std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_14).clone(),
                            ))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { ;
let __begin1 : Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )) ;
;
;
let __end1 : Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) ;
;
;
'loop_: for _ in Iterator::new( (__begin1 .as_pointer() ).bind_lvalue() , (__end1 .as_pointer() ).bind_lvalue_const() ) { let i : Ptr< i32 > = (Indirection::indirection((__begin1 .as_pointer() ).bind_lvalue_const())).as_pointer() ;
;
;
{ temporary!(__tmp_56: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_15: Ptr< std_suspend_always >  = temporary!(__tmp_56 = Rc::new(RefCell::new(( { std_generator_int_ref__promise_type::yield_value_2 ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( (i ).clone() ) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_15 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_15 = __awaiter_15.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_57: Value<std_coroutine_handle_std_generator_int_ref__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_15 ).clone()) , ( { std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_15 ).clone()) , ) } ) } } ;
} } } ( { std___generator_promise_int_ref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            std___generator_promise_int_ref_::unhandled_exception(LvalueRef::bind(
                                field_ptr!(__promise, __base),
                            ))
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_58: Value<std___generator_promise_int_ref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_16: Ptr<std___generator_promise_int_ref__Final> = temporary!(
                            __tmp_58 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_ref_::final_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std___generator_promise_int_ref__Final::await_ready(LvalueRef::bind(
                                (__awaiter_16).clone(),
                            ))
                        }) {
                            let __await_suspend = {
                                let __awaiter_16 = __awaiter_16.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_59: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_59 = Rc::new(RefCell::new(
                                                        ({
                                                            std___generator_promise_int_ref__Final::await_suspend_2_struct_std_generator_int_ref__promise_type ( LvalueRef::bind((__awaiter_16 ).clone()) , ( { std_coroutine_handle_std_generator_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std___generator_promise_int_ref__Final::await_resume(LvalueRef::bind(
                                (__awaiter_16).clone(),
                            ))
                        })
                    }
                };
            }
        }
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Tree_ {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub l: Ptr<Tree_>,
    #[offset(16)]
    #[byte_size(8)]
    pub r: Ptr<Tree_>,
}
pub fn walk_55(__return: Ptr<std_generator_int__void__void_>, mut t: Ptr<Tree_>) {
    let __promise = {
        let __p = Ptr::alloc(<std_generator_int__promise_type as ZeroInitialization>::zero_init());
        std_generator_int__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        std_generator_int__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _ = &t;
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_60: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_17: Ptr<std_suspend_always> = temporary!(
                            __tmp_60 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_refref_::initial_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_17).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_17 = __awaiter_17.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_61: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_17).clone()),
                                                ({
                                                    std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_61 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_17).clone(),
                            ))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { if ! ( t ).is_null() { { temporary!(__tmp_64: Value<std_generator_int__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_63: Value<std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_62: Value<std_generator_int__promise_type_Nested_std_generator_int__void__void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_18: Ptr< std_generator_int__promise_type_Nested_std_generator_int__void__void__ >  = temporary!(__tmp_62, ( { temporary!(__tmp_63 = Rc::new(RefCell::new(std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ { range : temporary!(__tmp_64, ( { walk_55 ( __tmp_64.as_pointer() , t .with(|__s| __s . l .clone()) , ) } ) ) , allocator : CxxAllocator::zero_init() , } ))); std_generator_int__promise_type::yield_value_4_int_void_void_class_std_allocator_enum_std_byte_ ( LvalueRef::bind((__promise ).clone()) , __tmp_62.as_pointer() , ParameterObject::bind(__tmp_63.as_pointer()) , ) } ) ) ;if !(( { std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_ready ( LvalueRef::bind((__awaiter_18 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_18 = __awaiter_18.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_65: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_65 = Rc::new(RefCell::new(( { std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_suspend ( LvalueRef::bind((__awaiter_18 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_resume ( LvalueRef::bind((__awaiter_18 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_66: Value<std_generator_int__promise_type_Copy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_19: Ptr< std_generator_int__promise_type_Copy >  = temporary!(__tmp_66 = Rc::new(RefCell::new(( { std_generator_int__promise_type::yield_value_3 ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( field_ptr!(t , v) ) , ) } ) ))) ;if !(( { std_generator_int__promise_type_Copy::await_ready ( LvalueRef::bind((__awaiter_19 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_19 = __awaiter_19.clone();let __frame = __frame.clone(); move ||  { ( { std_generator_int__promise_type_Copy::await_suspend ( LvalueRef::bind((__awaiter_19 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , ) } ) ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_generator_int__promise_type_Copy::await_resume ( LvalueRef::bind((__awaiter_19 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_69: Value<std_generator_int__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_68: Value<std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_67: Value<std_generator_int__promise_type_Nested_std_generator_int__void__void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_20: Ptr< std_generator_int__promise_type_Nested_std_generator_int__void__void__ >  = temporary!(__tmp_67, ( { temporary!(__tmp_68 = Rc::new(RefCell::new(std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ { range : temporary!(__tmp_69, ( { walk_55 ( __tmp_69.as_pointer() , t .with(|__s| __s . r .clone()) , ) } ) ) , allocator : CxxAllocator::zero_init() , } ))); std_generator_int__promise_type::yield_value_4_int_void_void_class_std_allocator_enum_std_byte_ ( LvalueRef::bind((__promise ).clone()) , __tmp_67.as_pointer() , ParameterObject::bind(__tmp_68.as_pointer()) , ) } ) ) ;if !(( { std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_ready ( LvalueRef::bind((__awaiter_20 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_20 = __awaiter_20.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_70: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_70 = Rc::new(RefCell::new(( { std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_suspend ( LvalueRef::bind((__awaiter_20 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_resume ( LvalueRef::bind((__awaiter_20 ).clone()) , ) } ) } } ;
} } ( { std___generator_promise_int_refref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            std___generator_promise_int_refref_::unhandled_exception(
                                LvalueRef::bind(field_ptr!(__promise, __base)),
                            )
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_71: Value<std___generator_promise_int_refref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_21: Ptr<std___generator_promise_int_refref__Final> = temporary!(
                            __tmp_71 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_refref_::final_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std___generator_promise_int_refref__Final::await_ready(LvalueRef::bind(
                                (__awaiter_21).clone(),
                            ))
                        }) {
                            let __await_suspend = {
                                let __awaiter_21 = __awaiter_21.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_72: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_72 = Rc::new(RefCell::new(
                                                        ({
                                                            std___generator_promise_int_refref__Final::await_suspend_2_struct_std_generator_int__promise_type ( LvalueRef::bind((__awaiter_21 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std___generator_promise_int_refref__Final::await_resume(
                                LvalueRef::bind((__awaiter_21).clone()),
                            )
                        })
                    }
                };
            }
        }
    });
}
pub fn crefs_56(__return: Ptr<std_generator_const_int_ref__void__void_>) {
    let __promise = {
        let __p = Ptr::alloc(
            <std_generator_const_int_ref__promise_type as ZeroInitialization>::zero_init(),
        );
        std_generator_const_int_ref__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        std_generator_const_int_ref__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_73: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_22: Ptr<std_suspend_always> = temporary!(
                            __tmp_73 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_const_int_ref_::initial_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_22).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_22 = __awaiter_22.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_74: Value<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_22).clone()),
                                                ({
                                                    std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_74 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_22).clone(),
                            ))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_76: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_75: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_23: Ptr< std_suspend_always >  = temporary!(__tmp_75 = Rc::new(RefCell::new(( { temporary!(__tmp_76 = Rc::new(RefCell::new(5 ))); std_generator_const_int_ref__promise_type::yield_value_2 ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( __tmp_76.as_pointer() ) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_23 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_23 = __awaiter_23.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_77: Value<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_23 ).clone()) , ( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_77 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_23 ).clone()) , ) } ) } } ;
} ( { std___generator_promise_const_int_ref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            std___generator_promise_const_int_ref_::unhandled_exception(
                                LvalueRef::bind(field_ptr!(__promise, __base)),
                            )
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_78: Value<std___generator_promise_const_int_ref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_24: Ptr<std___generator_promise_const_int_ref__Final> = temporary!(
                            __tmp_78 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_const_int_ref_::final_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std___generator_promise_const_int_ref__Final::await_ready(
                                LvalueRef::bind((__awaiter_24).clone()),
                            )
                        }) {
                            let __await_suspend = {
                                let __awaiter_24 = __awaiter_24.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_79: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_79 = Rc::new(RefCell::new(
                                                        ({
                                                            std___generator_promise_const_int_ref__Final::await_suspend_2_struct_std_generator_const_int_ref__promise_type ( LvalueRef::bind((__awaiter_24 ).clone()) , ( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std___generator_promise_const_int_ref__Final::await_resume(
                                LvalueRef::bind((__awaiter_24).clone()),
                            )
                        })
                    }
                };
            }
        }
    });
}
pub fn mixed_57(__return: Ptr<std_generator_const_int_ref__void__void_>) {
    let __promise = {
        let __p = Ptr::alloc(
            <std_generator_const_int_ref__promise_type as ZeroInitialization>::zero_init(),
        );
        std_generator_const_int_ref__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        std_generator_const_int_ref__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_80: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_25: Ptr<std_suspend_always> = temporary!(
                            __tmp_80 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_const_int_ref_::initial_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_25).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_25 = __awaiter_25.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_81: Value<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_25).clone()),
                                                ({
                                                    std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_81 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_25).clone(),
                            ))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { object!(v, (CxxVector<i32> ), |v| CxxVector::construct((v.clone()), (((Rc::new(RefCell::new(CxxInitializerList::new(((Rc::new(RefCell::new(Box::<[_]>::from( [ 7 , 8 , ] ) ))).decay() ), 2) ))).as_pointer()).bind_parameter_object(),)) ); ;
;
{ temporary!(__tmp_83: Value<std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_82: Value<std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_26: Ptr< std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__ >  = temporary!(__tmp_82, ( { temporary!(__tmp_83 = Rc::new(RefCell::new(std_ranges_elements_of_std_vector_int__std_allocator_int___ref__std_allocator_std_byte__ { range : v .as_pointer() , allocator : CxxAllocator::zero_init() , } ))); std_generator_const_int_ref__promise_type::yield_value_6_class_std_vector_int__ref_class_std_allocator_enum_std_byte_ ( LvalueRef::bind((__promise ).clone()) , __tmp_82.as_pointer() , ParameterObject::bind(__tmp_83.as_pointer()) , ) } ) ) ;if !(( { std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__::await_ready ( LvalueRef::bind((__awaiter_26 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_26 = __awaiter_26.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_84: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_84 = Rc::new(RefCell::new(( { std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__::await_suspend ( LvalueRef::bind((__awaiter_26 ).clone()) , ( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__int__void__::await_resume ( LvalueRef::bind((__awaiter_26 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_87: Value<std_generator_const_int_ref__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_86: Value<std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_85: Value<std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_27: Ptr< std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__ >  = temporary!(__tmp_85, ( { temporary!(__tmp_86 = Rc::new(RefCell::new(std_ranges_elements_of_std_generator_const_int_ref__void__void__refref__std_allocator_std_byte__ { range : temporary!(__tmp_87, ( { crefs_56 ( __tmp_87.as_pointer() , ) } ) ) , allocator : CxxAllocator::zero_init() , } ))); std_generator_const_int_ref__promise_type::yield_value_4_const_int_ref_void_void_class_std_allocator_enum_std_byte_ ( LvalueRef::bind((__promise ).clone()) , __tmp_85.as_pointer() , ParameterObject::bind(__tmp_86.as_pointer()) , ) } ) ) ;if !(( { std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__::await_ready ( LvalueRef::bind((__awaiter_27 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_27 = __awaiter_27.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_88: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_88 = Rc::new(RefCell::new(( { std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__::await_suspend ( LvalueRef::bind((__awaiter_27 ).clone()) , ( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_generator_const_int_ref__promise_type_Nested_std_generator_const_int_ref__void__void__::await_resume ( LvalueRef::bind((__awaiter_27 ).clone()) , ) } ) } } ;
{ temporary!(__tmp_90: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_89: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_28: Ptr< std_suspend_always >  = temporary!(__tmp_89 = Rc::new(RefCell::new(( { temporary!(__tmp_90 = Rc::new(RefCell::new(99 ))); std_generator_const_int_ref__promise_type::yield_value_2 ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( __tmp_90.as_pointer() ) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_28 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_28 = __awaiter_28.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_91: Value<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_28 ).clone()) , ( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_91 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_28 ).clone()) , ) } ) } } ;
} ( { std___generator_promise_const_int_ref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            std___generator_promise_const_int_ref_::unhandled_exception(
                                LvalueRef::bind(field_ptr!(__promise, __base)),
                            )
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_92: Value<std___generator_promise_const_int_ref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_29: Ptr<std___generator_promise_const_int_ref__Final> = temporary!(
                            __tmp_92 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_const_int_ref_::final_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std___generator_promise_const_int_ref__Final::await_ready(
                                LvalueRef::bind((__awaiter_29).clone()),
                            )
                        }) {
                            let __await_suspend = {
                                let __awaiter_29 = __awaiter_29.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_93: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_93 = Rc::new(RefCell::new(
                                                        ({
                                                            std___generator_promise_const_int_ref__Final::await_suspend_2_struct_std_generator_const_int_ref__promise_type ( LvalueRef::bind((__awaiter_29 ).clone()) , ( { std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std___generator_promise_const_int_ref__Final::await_resume(
                                LvalueRef::bind((__awaiter_29).clone()),
                            )
                        })
                    }
                };
            }
        }
    });
}
pub fn thrower_58(__return: Ptr<std_generator_int__void__void_>) {
    let __promise = {
        let __p = Ptr::alloc(<std_generator_int__promise_type as ZeroInitialization>::zero_init());
        std_generator_int__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        std_generator_int__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_94: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_30: Ptr<std_suspend_always> = temporary!(
                            __tmp_94 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_refref_::initial_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_30).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_30 = __awaiter_30.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_95: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_30).clone()),
                                                ({
                                                    std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_95 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_30).clone(),
                            ))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { { temporary!(__tmp_97: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_96: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_31: Ptr< std_suspend_always >  = temporary!(__tmp_96 = Rc::new(RefCell::new(( { temporary!(__tmp_97 = Rc::new(RefCell::new(1 ))); std_generator_int__promise_type::yield_value_2 ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( __tmp_97.as_pointer() ) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_31 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_31 = __awaiter_31.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_98: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_31 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_98 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_31 ).clone()) , ) } ) } } ;
::libcc2rs::throw({ let __p = Ptr::alloc(<std_runtime_error  as ZeroInitialization>::zero_init()); std_runtime_error::constructor_2(__p.clone(), Ptr::<i8 >::from_string_literal(b"inner" ) ) ;
__p } , "std::runtime_error", [("St13runtime_error", |__p| Box::new(__p)), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ]) ;
} ( { std___generator_promise_int_refref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            std___generator_promise_int_refref_::unhandled_exception(
                                LvalueRef::bind(field_ptr!(__promise, __base)),
                            )
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_99: Value<std___generator_promise_int_refref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_32: Ptr<std___generator_promise_int_refref__Final> = temporary!(
                            __tmp_99 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_refref_::final_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std___generator_promise_int_refref__Final::await_ready(LvalueRef::bind(
                                (__awaiter_32).clone(),
                            ))
                        }) {
                            let __await_suspend = {
                                let __awaiter_32 = __awaiter_32.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_100: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_100 = Rc::new(RefCell::new(
                                                        ({
                                                            std___generator_promise_int_refref__Final::await_suspend_2_struct_std_generator_int__promise_type ( LvalueRef::bind((__awaiter_32 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std___generator_promise_int_refref__Final::await_resume(
                                LvalueRef::bind((__awaiter_32).clone()),
                            )
                        })
                    }
                };
            }
        }
    });
}
pub fn outer_59(__return: Ptr<std_generator_int__void__void_>) {
    let __promise = {
        let __p = Ptr::alloc(<std_generator_int__promise_type as ZeroInitialization>::zero_init());
        std_generator_int__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        std_generator_int__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_101: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_33: Ptr<std_suspend_always> = temporary!(
                            __tmp_101 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_refref_::initial_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_33).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_33 = __awaiter_33.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_102: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_33).clone()),
                                                ({
                                                    std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_102 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_33).clone(),
                            ))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { match ::libcc2rs::coroutine::catch::<()>(&["St9exception", ], async {  { { temporary!(__tmp_105: Value<std_generator_int__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_104: Value<std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_103: Value<std_generator_int__promise_type_Nested_std_generator_int__void__void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_34: Ptr< std_generator_int__promise_type_Nested_std_generator_int__void__void__ >  = temporary!(__tmp_103, ( { temporary!(__tmp_104 = Rc::new(RefCell::new(std_ranges_elements_of_std_generator_int__void__void__refref__std_allocator_std_byte__ { range : temporary!(__tmp_105, ( { thrower_58 ( __tmp_105.as_pointer() , ) } ) ) , allocator : CxxAllocator::zero_init() , } ))); std_generator_int__promise_type::yield_value_4_int_void_void_class_std_allocator_enum_std_byte_ ( LvalueRef::bind((__promise ).clone()) , __tmp_103.as_pointer() , ParameterObject::bind(__tmp_104.as_pointer()) , ) } ) ) ;if !(( { std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_ready ( LvalueRef::bind((__awaiter_34 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_34 = __awaiter_34.clone();let __frame = __frame.clone(); move ||  { ::libcc2rs::coroutine::Resumption::Transfer({ temporary!(__tmp_106: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_coroutine_handle_void_::address ( LvalueRef::bind(temporary!(__tmp_106 = Rc::new(RefCell::new(( { std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_suspend ( LvalueRef::bind((__awaiter_34 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , ) } ) )))) , ) } ) } ) } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_generator_int__promise_type_Nested_std_generator_int__void__void__::await_resume ( LvalueRef::bind((__awaiter_34 ).clone()) , ) } ) } } ;
; ::libcc2rs::Flow::Next } }).await { Ok(::libcc2rs::Flow::Next) => {} Err(__caught) => { if let Some(__thrown) = __caught.get::<Ptr< std_exception > >("St9exception") { let e : Ptr< std_exception > = (__thrown ).clone() ;
printf!( b"[%s] " , ( { std_exception::what_virtual ( LvalueRef::bind((e ).clone()) , ) } ) ) ;
} else { unreachable!() } } _ => unreachable!(), } ;
{ temporary!(__tmp_108: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_107: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_35: Ptr< std_suspend_always >  = temporary!(__tmp_107 = Rc::new(RefCell::new(( { temporary!(__tmp_108 = Rc::new(RefCell::new(2 ))); std_generator_int__promise_type::yield_value_2 ( LvalueRef::bind((__promise ).clone()) , RvalueRef ::bind ( __tmp_108.as_pointer() ) , ) } ) ))) ;if !(( { std_suspend_always::await_ready ( LvalueRef::bind((__awaiter_35 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_35 = __awaiter_35.clone();let __frame = __frame.clone(); move ||  { { temporary!(__tmp_109: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_suspend_always::await_suspend ( LvalueRef::bind((__awaiter_35 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_109 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , ) } ) , ) } ) } ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_suspend_always::await_resume ( LvalueRef::bind((__awaiter_35 ).clone()) , ) } ) } } ;
::libcc2rs::throw({ let __p = Ptr::alloc(<std_runtime_error  as ZeroInitialization>::zero_init()); std_runtime_error::constructor_2(__p.clone(), Ptr::<i8 >::from_string_literal(b"outer" ) ) ;
__p } , "std::runtime_error", [("St13runtime_error", |__p| Box::new(__p)), ("St9exception", |__p| Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)))), ]) ;
} ( { std___generator_promise_int_refref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            std___generator_promise_int_refref_::unhandled_exception(
                                LvalueRef::bind(field_ptr!(__promise, __base)),
                            )
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_110: Value<std___generator_promise_int_refref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_36: Ptr<std___generator_promise_int_refref__Final> = temporary!(
                            __tmp_110 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_refref_::final_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std___generator_promise_int_refref__Final::await_ready(LvalueRef::bind(
                                (__awaiter_36).clone(),
                            ))
                        }) {
                            let __await_suspend = {
                                let __awaiter_36 = __awaiter_36.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_111: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_111 = Rc::new(RefCell::new(
                                                        ({
                                                            std___generator_promise_int_refref__Final::await_suspend_2_struct_std_generator_int__promise_type ( LvalueRef::bind((__awaiter_36 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std___generator_promise_int_refref__Final::await_resume(
                                LvalueRef::bind((__awaiter_36).clone()),
                            )
                        })
                    }
                };
            }
        }
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Guard {}
impl Destructible for Guard {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"guard")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => 0,
                false => -1,
            }
        };
    }
}
pub fn forever_60(__return: Ptr<std_generator_int__void__void_>) {
    let __promise = {
        let __p = Ptr::alloc(<std_generator_int__promise_type as ZeroInitialization>::zero_init());
        std_generator_int__promise_type::constructor_1(__p.clone());
        __p
    };
    let __frame = ::libcc2rs::coroutine::Handle::create((__promise).to_any());
    ({
        std_generator_int__promise_type::get_return_object(
            LvalueRef::bind((__promise).clone()),
            __return.clone(),
        )
    });
    ::libcc2rs::coroutine::start(&__frame, {
        let __frame = __frame.clone();
        async move {
            {
                let _owned___promise = ::libcc2rs::coroutine::OnDrop::new({
                    let __promise = __promise.clone();
                    move || {
                        {
                            let __p = __promise;
                            if !__p.is_null() {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                                __p.delete();
                            }
                        };
                    }
                });
                {
                    temporary!(__tmp_112: Value<std_suspend_always > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_37: Ptr<std_suspend_always> = temporary!(
                            __tmp_112 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_refref_::initial_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std_suspend_always::await_ready(LvalueRef::bind((__awaiter_37).clone()))
                        }) {
                            let __await_suspend = {
                                let __awaiter_37 = __awaiter_37.clone();
                                let __frame = __frame.clone();
                                move || {
                                    {
                                        temporary!(__tmp_113: Value<std_coroutine_handle_std_generator_int__void__void__promise_type_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_suspend_always::await_suspend(
                                                LvalueRef::bind((__awaiter_37).clone()),
                                                ({
                                                    std_coroutine_handle_std_generator_int__void__void__promise_type_::to_std_coroutine_handle_void_ ( LvalueRef::bind(temporary!(__tmp_113 = Rc::new(RefCell::new(( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) )))) , )
                                                }),
                                            )
                                        })
                                    };
                                    ::libcc2rs::coroutine::Resumption::Suspend
                                }
                            };
                            ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await;
                        }
                        ({
                            std_suspend_always::await_resume(LvalueRef::bind(
                                (__awaiter_37).clone(),
                            ))
                        })
                    }
                };
                let __result = ::libcc2rs::coroutine::catch::<()>(&["..."], async { { { let g : Value<Guard > = Rc::new(RefCell::new(<Guard >::default() )) ;
;
let _dtor_g = DestroyGuard::new(&g) ;
;
{ let i : Value<i32 > = Rc::new(RefCell::new(0 )) ;
;
;
'loop_: while true { 'for_body: { { temporary!(__tmp_114: Value<std_generator_int__promise_type_Copy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{ let __awaiter_38: Ptr< std_generator_int__promise_type_Copy >  = temporary!(__tmp_114 = Rc::new(RefCell::new(( { std_generator_int__promise_type::yield_value_3 ( LvalueRef::bind((__promise ).clone()) , LvalueRef ::bind ( i .as_pointer() ) , ) } ) ))) ;if !(( { std_generator_int__promise_type_Copy::await_ready ( LvalueRef::bind((__awaiter_38 ).clone()) , ) } ) ){ let __await_suspend = { let __awaiter_38 = __awaiter_38.clone();let __frame = __frame.clone(); move ||  { ( { std_generator_int__promise_type_Copy::await_suspend ( LvalueRef::bind((__awaiter_38 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , ) } ) ; ::libcc2rs::coroutine::Resumption::Suspend } }; ::libcc2rs::coroutine::suspend(&__frame, __await_suspend).await; } ( { std_generator_int__promise_type_Copy::await_resume ( LvalueRef::bind((__awaiter_38 ).clone()) , ) } ) } } ;
} (*i.borrow_mut()) . prefix_inc () ;
} } } ( { std___generator_promise_int_refref_::return_void ( LvalueRef::bind(field_ptr!(__promise , __base) ) , ) } ) ;
return ::libcc2rs::Flow::Return ( () ) ;
;
; ::libcc2rs::Flow::Next } }).await;
                if let Err(__caught) = __result {
                    ::libcc2rs::coroutine::unhandled(&__frame, __caught, || {
                        ({
                            std___generator_promise_int_refref_::unhandled_exception(
                                LvalueRef::bind(field_ptr!(__promise, __base)),
                            )
                        });
                    })
                    .await;
                }
                {
                    temporary!(__tmp_115: Value<std___generator_promise_int_refref__Final > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __awaiter_39: Ptr<std___generator_promise_int_refref__Final> = temporary!(
                            __tmp_115 = Rc::new(RefCell::new(
                                ({
                                    std___generator_promise_int_refref_::final_suspend(
                                        LvalueRef::bind(field_ptr!(__promise, __base)),
                                    )
                                })
                            ))
                        );
                        if !({
                            std___generator_promise_int_refref__Final::await_ready(LvalueRef::bind(
                                (__awaiter_39).clone(),
                            ))
                        }) {
                            let __await_suspend = {
                                let __awaiter_39 = __awaiter_39.clone();
                                let __frame = __frame.clone();
                                move || {
                                    ::libcc2rs::coroutine::Resumption::Transfer({
                                        temporary!(__tmp_116: Value<std_coroutine_handle_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                                        ({
                                            std_coroutine_handle_void_::address(LvalueRef::bind(
                                                temporary!(
                                                    __tmp_116 = Rc::new(RefCell::new(
                                                        ({
                                                            std___generator_promise_int_refref__Final::await_suspend_2_struct_std_generator_int__promise_type ( LvalueRef::bind((__awaiter_39 ).clone()) , ( { std_coroutine_handle_std_generator_int__void__void__promise_type_::from_address ( __frame.clone() , ) } ) , )
                                                        })
                                                    ))
                                                ),
                                            ))
                                        })
                                    })
                                }
                            };
                            ::libcc2rs::coroutine::suspend_last(&__frame, __await_suspend).await;
                        }
                        ({
                            std___generator_promise_int_refref__Final::await_resume(
                                LvalueRef::bind((__awaiter_39).clone()),
                            )
                        })
                    }
                };
            }
        }
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_117: Value<std_generator_int__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_generator_int__void__void_> =
            temporary!(__tmp_117, ({ iota_51(__tmp_117.as_pointer(), 4,) }));
        object!(__begin1, (std_generator_int__Iterator), |__begin1| ({
            std_generator_int__void__void_::begin(
                LvalueRef::bind((__range1).clone()),
                __begin1.clone(),
            )
        }));
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new(
            ({ std_generator_int__void__void_::end(LvalueRef::bind((__range1).clone())) }),
        ));
        'loop_: while !({
            operator_eq_17(LvalueRef::bind(__begin1.as_pointer()), {
                (*__end1.borrow())
            })
        }) {
            'for_body: {
                let mut i: i32 = (({
                    std_generator_int__Iterator::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .as_pointer()
                .read());
                printf!(b"%d ", i);
            }
            std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(__begin1.as_pointer()));
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    {
        temporary!(__tmp_118: Value<std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_ > = temporary!(__tmp_118, ( { strs_52 ( __tmp_118.as_pointer() , ) } ) ) ;
        object!(
            __begin1,
            (std_generator_std_basic_string_char___Iterator),
            |__begin1| ({
                std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_::begin ( LvalueRef::bind((__range1 ).clone()) , __begin1.clone() , )
            })
        );
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new(
            ({
                std_generator_std_basic_string_char__std_char_traits_char___std_allocator_char____void__void_::end ( LvalueRef::bind((__range1 ).clone()) , )
            }),
        ));
        'loop_: while !({
            operator_eq_45(LvalueRef::bind(__begin1.as_pointer()), {
                (*__end1.borrow())
            })
        }) {
            'for_body: {
                let s: Ptr<Vec<i8>> = ({
                    std_generator_std_basic_string_char___Iterator::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .as_pointer();
                printf!(b"%s ", (s.decay()));
            }
            std_generator_std_basic_string_char___Iterator::operator_inc_5(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    object!(v, (CxxVector<Vec<i8>>), |v| {
        temporary!(__tmp_119: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (v.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_119 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"bb")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_120: Value<std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_ > = temporary!(__tmp_120, ( { refs_53 ( __tmp_120.as_pointer() , LvalueRef ::bind ( v .as_pointer() ) , ) } ) ) ;
        object!(
            __begin1,
            (std_generator_const_std_basic_string_char__ref__Iterator),
            |__begin1| ({
                std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_::begin ( LvalueRef::bind((__range1 ).clone()) , __begin1.clone() , )
            })
        );
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new(
            ({
                std_generator_const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__void__void_::end ( LvalueRef::bind((__range1 ).clone()) , )
            }),
        ));
        'loop_: while !({
            operator_eq_46(LvalueRef::bind(__begin1.as_pointer()), {
                (*__end1.borrow())
            })
        }) {
            'for_body: {
                let s: Ptr<Vec<i8>> = ({
                    std_generator_const_std_basic_string_char__ref__Iterator::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .const_cast();
                printf!(
                    b"%s %d ",
                    (s.decay()),
                    (({ (s).clone() } == { ({ (*v.borrow()).element((0_usize)) }) }) as i32)
                );
            }
            std_generator_const_std_basic_string_char__ref__Iterator::operator_inc_5(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    object!(m, (CxxVector<i32>), |m| CxxVector::construct(
        (m.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_121: Value<std_generator_int_ref__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_generator_int_ref__void__void_> = temporary!(
            __tmp_121,
            ({ muts_54(__tmp_121.as_pointer(), LvalueRef::bind(m.as_pointer()),) })
        );
        object!(__begin1, (std_generator_int_ref__Iterator), |__begin1| ({
            std_generator_int_ref__void__void_::begin(
                LvalueRef::bind((__range1).clone()),
                __begin1.clone(),
            )
        }));
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new(
            ({ std_generator_int_ref__void__void_::end(LvalueRef::bind((__range1).clone())) }),
        ));
        'loop_: while !({
            operator_eq_47(LvalueRef::bind(__begin1.as_pointer()), {
                (*__end1.borrow())
            })
        }) {
            'for_body: {
                let i: Ptr<i32> = ({
                    std_generator_int_ref__Iterator::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .as_pointer();
                {
                    i.with_mut(|__v| *__v = *__v * 10)
                };
            }
            std_generator_int_ref__Iterator::operator_inc_5(LvalueRef::bind(__begin1.as_pointer()));
        }
    }
    printf!(
        b"%d %d\n",
        (({ (*m.borrow()).element((0_usize)) }).read()),
        (({ (*m.borrow()).element((2_usize)) }).read())
    );
    let a: Value<Tree_> = Rc::new(RefCell::new(Tree_ {
        v: 1,
        l: Ptr::<Tree_>::null(),
        r: Ptr::<Tree_>::null(),
    }));
    let c: Value<Tree_> = Rc::new(RefCell::new(Tree_ {
        v: 3,
        l: Ptr::<Tree_>::null(),
        r: Ptr::<Tree_>::null(),
    }));
    let d: Value<Tree_> = Rc::new(RefCell::new(Tree_ {
        v: 5,
        l: Ptr::<Tree_>::null(),
        r: Ptr::<Tree_>::null(),
    }));
    let b: Value<Tree_> = Rc::new(RefCell::new(Tree_ {
        v: 2,
        l: (a.as_pointer()),
        r: (c.as_pointer()),
    }));
    let e: Value<Tree_> = Rc::new(RefCell::new(Tree_ {
        v: 4,
        l: (b.as_pointer()),
        r: (d.as_pointer()),
    }));
    {
        temporary!(__tmp_122: Value<std_generator_int__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_generator_int__void__void_> = temporary!(
            __tmp_122,
            ({ walk_55(__tmp_122.as_pointer(), (e.as_pointer()),) })
        );
        object!(__begin1, (std_generator_int__Iterator), |__begin1| ({
            std_generator_int__void__void_::begin(
                LvalueRef::bind((__range1).clone()),
                __begin1.clone(),
            )
        }));
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new(
            ({ std_generator_int__void__void_::end(LvalueRef::bind((__range1).clone())) }),
        ));
        'loop_: while !({
            operator_eq_17(LvalueRef::bind(__begin1.as_pointer()), {
                (*__end1.borrow())
            })
        }) {
            'for_body: {
                let mut i: i32 = (({
                    std_generator_int__Iterator::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .as_pointer()
                .read());
                printf!(b"%d ", i);
            }
            std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(__begin1.as_pointer()));
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    {
        temporary!(__tmp_123: Value<std_generator_const_int_ref__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_generator_const_int_ref__void__void_> =
            temporary!(__tmp_123, ({ mixed_57(__tmp_123.as_pointer(),) }));
        object!(
            __begin1,
            (std_generator_const_int_ref__Iterator),
            |__begin1| ({
                std_generator_const_int_ref__void__void_::begin(
                    LvalueRef::bind((__range1).clone()),
                    __begin1.clone(),
                )
            })
        );
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new(
            ({
                std_generator_const_int_ref__void__void_::end(LvalueRef::bind((__range1).clone()))
            }),
        ));
        'loop_: while !({
            operator_eq_48(LvalueRef::bind(__begin1.as_pointer()), {
                (*__end1.borrow())
            })
        }) {
            'for_body: {
                let mut i: i32 = (({
                    std_generator_const_int_ref__Iterator::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read());
                printf!(b"%d ", i);
            }
            std_generator_const_int_ref__Iterator::operator_inc_5(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    match ::libcc2rs::catch::<()>(&["St9exception"], || {
        {
            temporary!(__tmp_124: Value<std_generator_int__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __range1: Ptr<std_generator_int__void__void_> =
                temporary!(__tmp_124, ({ outer_59(__tmp_124.as_pointer(),) }));
            object!(__begin1, (std_generator_int__Iterator), |__begin1| ({
                std_generator_int__void__void_::begin(
                    LvalueRef::bind((__range1).clone()),
                    __begin1.clone(),
                )
            }));
            let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new(
                ({ std_generator_int__void__void_::end(LvalueRef::bind((__range1).clone())) }),
            ));
            'loop_: while !({
                operator_eq_17(LvalueRef::bind(__begin1.as_pointer()), {
                    (*__end1.borrow())
                })
            }) {
                'for_body: {
                    let mut i: i32 = (({
                        std_generator_int__Iterator::operator_deref(LvalueRef::bind(
                            __begin1.as_pointer(),
                        ))
                    })
                    .as_pointer()
                    .read());
                    printf!(b"%d ", i);
                }
                std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(__begin1.as_pointer()));
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<std_exception>>("St9exception") {
                let e: Ptr<std_exception> = (__thrown).clone();
                {
                    let mut __bytes =
                        ({ std_exception::what_virtual(LvalueRef::bind((e).clone())) })
                            .to_c_u8_bytes();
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
    {
        temporary!(__tmp_125: Value<std_generator_int__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<std_generator_int__void__void_> =
            temporary!(__tmp_125, ({ forever_60(__tmp_125.as_pointer(),) }));
        object!(__begin1, (std_generator_int__Iterator), |__begin1| ({
            std_generator_int__void__void_::begin(
                LvalueRef::bind((__range1).clone()),
                __begin1.clone(),
            )
        }));
        let __end1: Value<std_default_sentinel_t> = Rc::new(RefCell::new(
            ({ std_generator_int__void__void_::end(LvalueRef::bind((__range1).clone())) }),
        ));
        'loop_: while !({
            operator_eq_17(LvalueRef::bind(__begin1.as_pointer()), {
                (*__end1.borrow())
            })
        }) {
            'for_body: {
                let mut i: i32 = (({
                    std_generator_int__Iterator::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .as_pointer()
                .read());
                if (i == 3) {
                    break 'loop_;
                }
            }
            std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(__begin1.as_pointer()));
        }
    }
    {
        temporary!(__tmp_128: Value<std_generator_int__void__void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_130: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_129: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_std_generator_cpp_100_47__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_127: Value<std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_132: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_131: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_126: Value<std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___ > = temporary!(__tmp_126, ( { temporary!(__tmp_127, ( { temporary!(__tmp_128, ( { forever_60 ( __tmp_128.as_pointer() , ) } ) ); temporary!(__tmp_129 = Rc::new(RefCell::new(( { temporary!(__tmp_130 = Rc::new(RefCell::new(FnPtr::<fn(i32 ,) -> i32 >::new ( | mut x : i32 , | -> i32 { { return ( x % 2 ) ;
} } ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_std_generator_cpp_100_47_ ( LvalueRef::bind(field_ptr!(filter_31.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_130.as_pointer() ) , ) } ) ))); operator_bitor_25 ( __tmp_127.as_pointer() , RvalueRef ::bind ( __tmp_128.as_pointer() ) , RvalueRef ::bind ( __tmp_129.as_pointer() ) , ) } ) ); temporary!(__tmp_131 = Rc::new(RefCell::new(( { temporary!(__tmp_132 = Rc::new(RefCell::new(3 ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(take_39.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_132.as_pointer() ) , ) } ) ))); operator_bitor_26 ( __tmp_126.as_pointer() , RvalueRef ::bind ( __tmp_127.as_pointer() ) , RvalueRef ::bind ( __tmp_131.as_pointer() ) , ) } ) ) ;
        object!(__begin1, (std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ ), |__begin1| ( { std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___::begin_5 ( LvalueRef::bind((__range1 ).clone()) , __begin1.clone() , ) } ) );
        let __end1 : Value<std_ranges_take_view_std_ranges_filter_view_std_generator_int____lambda_at_std_generator_cpp_100_47_____Sentinel_false_ > = Rc::new(RefCell::new(( { std_ranges_take_view_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47___::end_7 ( LvalueRef::bind((__range1 ).clone()) , ) } ) )) ;
        'loop_: while !({
            operator_eq_32(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut i : i32 = ((( { std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ :: operator_deref_8 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) } ) ).as_pointer().read()) ;
                printf!(b"%d ", i);
            }
            std_counted_iterator_std_ranges_filter_view_std_generator_int__void__void____lambda_at_std_generator_cpp_100_47____Iterator_ :: operator_inc_11 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    object!(g, (std_generator_int__void__void_), |g| ({
        iota_51(g.clone(), 3)
    }));
    object!(it, (std_generator_int__Iterator), |it| ({
        std_generator_int__void__void_::begin(LvalueRef::bind(g.as_pointer()), it.clone())
    }));
    std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(it.as_pointer()));
    printf!(
        b"%d\n",
        (({ std_generator_int__Iterator::operator_deref(LvalueRef::bind(it.as_pointer()),) })
            .as_pointer()
            .read())
    );
    std_generator_int__Iterator::operator_post_inc_6(LvalueRef::bind(it.as_pointer()), 0);
    std_generator_int__Iterator::operator_inc_5(LvalueRef::bind(it.as_pointer()));
    printf!(
        b"%d\n",
        (({
            operator_eq_17(
                LvalueRef::bind(it.as_pointer()),
                ({ std_generator_int__void__void_::end(LvalueRef::bind(g.as_pointer())) }),
            )
        }) as i32)
    );
    0
}
pub fn ref_28(object: LvalueRef<FnPtr<fn(i32) -> i32>>) -> Ptr<FnPtr<fn(i32) -> i32>> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn reference_wrapper_operator_Call_3(
    wrapper: LvalueRef<Const<Ptr<FnPtr<fn(i32) -> i32>>>>,
    args: RvalueRef<i32>,
) -> i32 {
    let wrapper = wrapper.const_cast();
    let args = args.as_pointer();
    return ({
        __invoke_4(
            LvalueRef::bind(({ (*wrapper.upgrade().deref()).clone() })),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn exchange_44(
    object: LvalueRef<std_coroutine_handle_std_generator_int__void__void__promise_type_>,
    value: RvalueRef<std_coroutine_handle_std_generator_int__void__void__promise_type_>,
) -> std_coroutine_handle_std_generator_int__void__void__promise_type_ {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: std_coroutine_handle_std_generator_int__void__void__promise_type_ =
        (*object.upgrade().deref()).clone();
    object.write({ (*value.upgrade().deref()).clone() });
    return old;
}
pub fn exchange_49(
    object: LvalueRef<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_>,
    value: RvalueRef<std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_>,
) -> std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_ =
        (*object.upgrade().deref()).clone();
    object.write({ (*value.upgrade().deref()).clone() });
    return old;
}
pub fn exchange_50(
    object: LvalueRef<std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_>,
    value: RvalueRef<std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_>,
) -> std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_ =
        (*object.upgrade().deref()).clone();
    object.write({ (*value.upgrade().deref()).clone() });
    return old;
}
impl Constructor<(RvalueRef<Self>,)>
    for std_coroutine_handle_std_generator_int__void__void__promise_type_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_coroutine_handle_std_generator_const_int_ref__void__void__promise_type_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_coroutine_handle_std_generator_const_int_ref__int__void__promise_type_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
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
pub struct std_ranges_views__Adjacent_2_;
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
pub struct std_ranges_views__Elements_1_;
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
pub struct std_ranges_views__Elements_0_;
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
pub struct std_ranges_empty_view_std_tuple___;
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
pub struct std_ranges_views__AdjacentTransform_2_;
impl MoveAssignable for std_generator_const_int_ref__Iterator {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_generator_const_int_ref__Iterator::move_assign is never defined")
    }
}
impl MoveAssignable for std_generator_const_int_ref__int__Iterator {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_generator_const_int_ref__int__Iterator::move_assign is never defined")
    }
}
impl MoveAssignable for std_generator_const_std_basic_string_char__ref__Iterator {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_generator_const_std_basic_string_char__ref__Iterator::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_generator_int_ref__Iterator {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_generator_int_ref__Iterator::move_assign is never defined")
    }
}
impl MoveAssignable for std_generator_std_basic_string_char___Iterator {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_generator_std_basic_string_char___Iterator::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = default_sentinel_0.with(|_| ());
    let _ = disable_sized_range_5.with(|_| ());
    let _ = begin_6.with(|_| ());
    let _ = end_7.with(|_| ());
    let _ = size_8.with(|_| ());
    let _ = empty_9.with(|_| ());
    let _ = enable_view_10.with(|_| ());
    let _ = enable_view_11.with(|_| ());
    let _ = cbegin_12.with(|_| ());
    let _ = cend_13.with(|_| ());
    let _ = advance_14.with(|_| ());
    let _ = distance_15.with(|_| ());
    let _ = prev_16.with(|_| ());
    let _ = find_if_18.with(|_| ());
    let _ = __cpp2rust_noop_promise_19.with(|_| ());
    let _ = __is_span_21.with(|_| ());
    let _ = empty_22.with(|_| ());
    let _ = _S_arity_29.with(|_| ());
    let _ = _S_has_simple_extra_args_30.with(|_| ());
    let _ = filter_31.with(|_| ());
    let _ = __is_empty_view_33.with(|_| ());
    let _ = __is_basic_string_view_34.with(|_| ());
    let _ = __is_iota_view_35.with(|_| ());
    let _ = __is_repeat_view_36.with(|_| ());
    let _ = _S_arity_37.with(|_| ());
    let _ = _S_has_simple_extra_args_38.with(|_| ());
    let _ = take_39.with(|_| ());
    let _ = elements_40.with(|_| ());
    let _ = elements_41.with(|_| ());
    let _ = adjacent_42.with(|_| ());
    let _ = adjacent_transform_43.with(|_| ());
}
