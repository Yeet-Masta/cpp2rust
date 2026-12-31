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
pub struct std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return libcc2rs::is_lt(
            ({
                StrongOrdering::from(
                    (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
                )
            }),
        );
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
impl std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { pub  fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) { let f = f.as_pointer(); field!(this, callable_).write(( { std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) ); } }
impl std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { pub  fn constructor_5_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) { let f = f.as_pointer(); field!(this, callable_).write(( { std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__2 ( RvalueRef ::bind ( (f ).clone() ) , ) } ) ); } }
impl std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { pub  fn constructor_5_3(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) { let f = f.as_pointer(); field!(this, callable_).write(( { std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__3 ( RvalueRef ::bind ( (f ).clone() ) , ) } ) ); } }
impl std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { pub  fn constructor_5_4(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) { let f = f.as_pointer(); field!(this, callable_).write(( { std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__4 ( RvalueRef ::bind ( (f ).clone() ) , ) } ) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { #[offset(0)] #[byte_size(8)] callable_ : Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > , }
impl std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { pub  fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ >>, ) { let other = other.const_cast(); field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>::null() ); if ! ( ( other.with(|__s| __s . callable_ .clone()) ).is_null() ) { let __rhs = ( { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone_virtual ( LvalueRef::bind(other.with(|__s| __s . callable_ .clone()) ) , ) } ) ;
field!(this , callable_) .write( __rhs ) ;
} } pub  fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ >, ) { let other = other.as_pointer(); field!(this, callable_).write(other.with(|__s| __s . callable_ .clone()) ); field!(other, callable_) .write( Ptr::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>::null() ) ;
} pub fn operator_call ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<i8> >>, ) { let this = this.const_cast(); let args = args.const_cast(); if ( this .with(|__s| __s . callable_ .clone()) ).is_null() { std::process::abort() ;
} ( { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call_virtual ( LvalueRef::bind(this .with(|__s| __s . callable_ .clone()) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
return ;
;
} fn make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20_ ( f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { let f = f.as_pointer(); ;
;
{ } return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} fn make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__2 ( f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { let f = f.as_pointer(); ;
;
{ } return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} fn make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__3 ( f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { let f = f.as_pointer(); ;
;
{ } return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} fn make_17_class__lambda_at_local_types_of_template_instances_cpp_43_20__4 ( f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { let f = f.as_pointer(); ;
;
{ } return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} }
impl Destructible for std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . callable_ .clone()) ; if !__p.is_null() { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } } ;
} }
impl std_function_int____ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_int____::make_17_class__lambda_at_local_types_of_template_instances_cpp_78_7_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int_>,
}
impl std_function_int____ {
    pub fn operator_call(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        return ({
            std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
                this.with(|__s| __s.callable_.clone()),
            ))
        });
    }
    fn make_17_class__lambda_at_local_types_of_template_instances_cpp_78_7_(
        f: RvalueRef<FnPtr<fn() -> i32>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl std_function_double____ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn() -> f64>>) {
        let f = f.as_pointer();
        field!(this, callable_).write(( { std_function_double____::make_17_class__lambda_at_local_types_of_template_instances_cpp_78_7_ ( RvalueRef ::bind ( (f ).clone() ) , ) } ) );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_double____ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_double_>,
}
impl std_function_double____ {
    pub fn operator_call(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        if (this.with(|__s| __s.callable_.clone())).is_null() {
            std::process::abort();
        }
        return ({
            std___cpp2rust_callable_base_double_::call_virtual(LvalueRef::bind(
                this.with(|__s| __s.callable_.clone()),
            ))
        });
    }
    fn make_17_class__lambda_at_local_types_of_template_instances_cpp_78_7_(
        f: RvalueRef<FnPtr<fn() -> f64>>,
    ) -> Ptr<std___cpp2rust_callable_base_double_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_double____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.callable_.clone());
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
pub struct std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { #[offset(0)] #[byte_size(8)] pub __vptr: VPtr<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable>, }
pub struct std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable { pub __type: TypeInfo, pub __cast:  fn(Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > , ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>, pub __delete:  fn(Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ), pub __destroy:  fn(Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ), pub call:  fn(LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>, LvalueRef<Const<Vec<i8> >>) , pub clone:  fn(LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > , pub type_:  fn(LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> LvalueRef<Const<std_type_info >>, }
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(c"St24__cpp2rust_callable_baseIvJRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEEE"),__cast: |__this, __type|  { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return Some(Box::new(__p.clone())); } None },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>, __a0: LvalueRef<Const<Vec<i8> >>,) { let __f = this.as_pointer().with(|__s| __s.__vptr).get().call; __f(this, __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { let __f = this.const_cast().with(|__s| __s.__vptr).get().clone; __f(this, ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> LvalueRef<Const<std_type_info >> { let __f = this.const_cast().with(|__s| __s.__vptr).get().type_; __f(this, ) } }
impl Polymorphic for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ) { let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>) { let __p = this.as_pointer(); let __p = __p.clone(); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >>, ) { let _a0 = _a0.const_cast(); field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); } }
impl Destructible for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); }  fn delete_object(this: Ptr<Self>) { Self::delete_virtual(this) } }
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_int_>) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_>,
    pub type_:
        fn(LvalueRef<Const<std___cpp2rust_callable_base_int_>>) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable =
        std___cpp2rust_callable_base_int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int_>(
                c"St24__cpp2rust_callable_baseIiJEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_int_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_int_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_int_::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_double__VTable>,
}
pub struct std___cpp2rust_callable_base_double__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_double_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_double_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_double_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_double_>) -> f64,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> Ptr<std___cpp2rust_callable_base_double_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__VTable =
        std___cpp2rust_callable_base_double__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_double_>(
                c"St24__cpp2rust_callable_baseIdJEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double_>() {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_double_>) -> f64 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> Ptr<std___cpp2rust_callable_base_double_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl Polymorphic for std___cpp2rust_callable_base_double_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___cpp2rust_callable_base_double_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___cpp2rust_callable_base_double_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_double_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_double_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_double_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_double_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
    }
}
impl Destructible for std___cpp2rust_callable_base_double_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___cpp2rust_callable_base_double_::__VTABLE_0));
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
#[byte_size(32)]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , #[offset(8)] #[byte_size(24)] f_ : FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> , }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(c"St19__cpp2rust_callableIZN2Ev2onIZNS0_4bindI1AEEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPT_MSC_FvSB_EEUlSB_E_EEvSB_SC_EUlSB_E_vJSB_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>, __a0: LvalueRef<Const<Vec<i8> >>,) { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn upcast(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ) -> Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_, __base))) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let args = args.const_cast(); { ( { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
return ;
;
} } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"ZN2Ev2onIZNS_4bindI1AEEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPT_MSB_FvSA_EEUlSA_E_EEvSA_SB_EUlSA_E_" ) , ) } ) ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(32)]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , #[offset(8)] #[byte_size(24)] f_ : FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> , }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>(c"St19__cpp2rust_callableIZN2Ev2onIZNS0_4bindI1BEEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPT_MSC_FvSB_EEUlSB_E_EEvSB_SC_EUlSB_E_vJSB_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>, __a0: LvalueRef<Const<Vec<i8> >>,) { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>>, )  -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 {  fn upcast(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 > ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2> for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ) -> Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2, __base))) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let args = args.const_cast(); { ( { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
return ;
;
} } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"ZN2Ev2onIZNS_4bindI1BEEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEPT_MSB_FvSA_EEUlSA_E_EEvSA_SB_EUlSA_E_" ) , ) } ) ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2 >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__2::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , #[offset(8)] #[byte_size(8)] f_ : FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> , }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>(c"St19__cpp2rust_callableIZN2Ev2onIZ4mainE3$_0EEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEET_EUlSA_E_vJSA_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>, __a0: LvalueRef<Const<Vec<i8> >>,) { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>>, )  -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 {  fn upcast(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 > ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3> for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ) -> Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3, __base))) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let args = args.const_cast(); { ( { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
return ;
;
} } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"ZN2Ev2onIZ4mainE3$_0EEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEET_EUlS9_E_" ) , ) } ) ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3 >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__3::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ , #[offset(8)] #[byte_size(8)] f_ : FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> , }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 { const __VTABLE_0: std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable = std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>(c"St19__cpp2rust_callableIZN2Ev2onIZ4mainE3$_0EEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEET_EUlSA_E_vJSA_EE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,|  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base))), __a0,) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base))), ) },}; pub  fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>, __a0: LvalueRef<Const<Vec<i8> >>,) { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::call_virtual(LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))), __a0,) } pub  fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>>, )  -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::clone_virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } pub  fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::type__virtual(LvalueRef::bind((this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base))), ) } }
impl Upcast<std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_> for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 {  fn upcast(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 > ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4> for std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ {  fn downcast(__p: Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > ) -> Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4, __base))) } }
impl Polymorphic for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 {  fn dynamic_cast<__D: 'static>(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 > ) -> Ptr<__D> { if __p.is_null() { return Ptr::null(); } let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__cast; __f(__p.clone(), ::std::any::TypeId::of::<__D>()).map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap()) } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 {  fn delete_virtual(__p: Ptr< std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 > ) { let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 {  fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4>) { let __p = this.as_pointer(); let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base)); let __f = __p.with(|__s| __s.__vptr).get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 { pub  fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >>, ) { let f = f.const_cast(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .copy_from() ); } pub  fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> >, ) { let f = f.as_pointer(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_1(field_ptr!(this, __base)) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::__VTABLE_0)); field!(this, f_).write((*f.upgrade().deref()) .move_from() ); } pub fn call ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let args = args.const_cast(); { ( { ({ ((*this .upgrade().deref()) . f_ ).clone() }) .call ( LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
return ;
;
} } pub fn clone ( this: LvalueRef<Const<Self>> , ) -> Ptr< std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_ > { let this = this.const_cast(); return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} pub fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let this = this.const_cast(); return LvalueRef ::bind ( (( { type_info_of_0 ( Ptr::<i8 >::from_string_literal(b"ZN2Ev2onIZ4mainE3$_0EEvRKNSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEET_EUlS9_E_" ) , ) } ) ).const_cast() ) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .copy_from() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4 >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_callable_base_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_43_20___void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__4::__VTABLE_0)); field!(this, f_).write((*_a0.upgrade().deref()) . f_ .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int_,
    #[offset(8)]
    #[byte_size(4)]
    f_: FnPtr<fn() -> i32>,
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__VTable = std___cpp2rust_callable_base_int__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>(c"St19__cpp2rust_callableIZ7counterIiEDavEUlvE_iJEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_int_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base))), ) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
        >,
    ) -> i32 {
        std___cpp2rust_callable_base_int_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        std___cpp2rust_callable_base_int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_int_>
    for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>
    for std___cpp2rust_callable_base_int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_int_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
        >,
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
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn() -> i32>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn() -> i32>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"Z7counterIiEDavEUlvE_")) })
                .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___int_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_double_,
    #[offset(8)]
    #[byte_size(8)]
    f_: FnPtr<fn() -> f64>,
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ {
    const __VTABLE_0: std___cpp2rust_callable_base_double__VTable = std___cpp2rust_callable_base_double__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>(c"St19__cpp2rust_callableIZ7counterIdEDavEUlvE_dJEE"),__cast: |__this, __type|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base)); if __type == ::std::any::TypeId::of::<()>() { return Some(Box::new(__p.to_any().clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>() { return Some(Box::new(__p.clone())); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable_base_double_>() { return Some(Box::new((__p).map_non_null(|__p| field_ptr!(__p, __base)).clone())); } None },__delete: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));__p.delete(); },__destroy: |__this|  { let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base)); Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base))), ) },clone: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base))), ) },type_: |__this, |  { std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base))), ) },};
    pub fn call_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
        >,
    ) -> f64 {
        std___cpp2rust_callable_base_double_::call_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>>,
    ) -> Ptr<std___cpp2rust_callable_base_double_> {
        std___cpp2rust_callable_base_double_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_double_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___cpp2rust_callable_base_double_>
    for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_
{
    fn upcast(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<
        std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
    > for std___cpp2rust_callable_base_double_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_callable_base_double_>,
    ) -> Ptr<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_>(offset_of_field!(std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_, __base)))
    }
}
impl Polymorphic
    for std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
        >,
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
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ {
    fn delete_virtual(
        __p: Ptr<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ {
    fn destroy_virtual(
        this: LvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn() -> f64>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_double_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn() -> f64>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_double_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::__VTABLE_0));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>) -> f64 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call() });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_double_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_0(Ptr::<i8>::from_string_literal(b"Z7counterIdEDavEUlvE_")) })
                .const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_double_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_double_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_local_types_of_template_instances_cpp_78_7___double_::__VTABLE_0));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true__ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}pub fn __cpp2rust_new_node_1 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______::constructor_2_1(__p.clone(), { (*args_1.upgrade().deref())  }, LvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_2 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_4(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >,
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
pub fn __cpp2rust_copied_5(
    __return: Ptr< CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_6(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_7(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_8(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_9(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> >>,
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
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(this, __allocator_).write(other.with(|__s| __s . __allocator_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ > = this .with(|__s| __s . __node_ .clone()) ;
;
;
field!(this , __node_) .write( other.with(|__s| __s . __node_ .clone()) ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> > = this .with(|__s| __s . __allocator_ .clone()) ;
;
;
field!(this , __allocator_) .write( other.with(|__s| __s . __allocator_ .clone()) ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
( { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) } ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . __node_ .clone()) ).is_null() ) { ( { __cpp2rust_delete_4 ( LvalueRef ::bind ( this .with(|__s| __s . __allocator_ .clone()) ) , this .with(|__s| __s . __node_ .clone()) , ) } ) ;
} { let __p = this .with(|__s| __s . __allocator_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_rvalue(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: LvalueRef<Const<Vec<i8> >>, ) { let key = key.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((((*key.upgrade().deref()) ) ).clone() ) ;
CxxVector::construct(((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())), ()) ;
} ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(88)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { #[offset(0)] #[byte_size(32)] pub __base : std___cpp2rust_tree_link , #[offset(32)] #[byte_size(56)] pub value : (Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) , }
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ {  fn upcast(__p: Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ > ) -> Ptr< std___cpp2rust_tree_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______> for std___cpp2rust_tree_link {  fn downcast(__p: Ptr< std___cpp2rust_tree_link > ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base))) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
} }
pub fn __cpp2rust_tree_next_10(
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
pub fn __cpp2rust_tree_previous_11(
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
pub fn __cpp2rust_tree_replace_12(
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
pub fn __cpp2rust_tree_rotate_left_13(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.right.clone());
    field!(link, right).write(up.with(|__s| __s.left.clone()));
    if !((up.with(|__s| __s.left.clone())).is_null()) {
        field!(up.with(|__s| __s.left.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_12((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_14(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = link.with(|__s| __s.left.clone());
    field!(link, left).write(up.with(|__s| __s.right.clone()));
    if !((up.with(|__s| __s.right.clone())).is_null()) {
        field!(up.with(|__s| __s.right.clone()), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_12((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_15(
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
                ({ __cpp2rust_tree_rotate_left_13((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_right_14((header).clone(), (grandparent).clone()) });
        } else {
            if ({ (link).clone() } == { parent.with(|__s| __s.left.clone()) }) {
                ({ __cpp2rust_tree_rotate_right_14((header).clone(), (parent).clone()) });
                link = (parent).clone();
                parent = link.with(|__s| __s.parent.clone());
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            ({ __cpp2rust_tree_rotate_left_13((header).clone(), (grandparent).clone()) });
        }
    }
    field!(header.with(|__s| __s.parent.clone()), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ > { let this = this.as_pointer(); let __rhs = ( { __cpp2rust_tree_next_10 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
let __rhs = ( { __cpp2rust_tree_next_10 ( this .with(|__s| __s . __link_ .clone()) , ) } ) ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_16(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { #[offset(0)] #[byte_size(8)] header_ : Ptr< std___cpp2rust_tree_link > , #[offset(8)] size_ : usize , #[offset(16)] #[byte_size(1)] compare_ : std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(17)] #[byte_size(1)] allocator_ : CxxAllocator<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>)> , }
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() ); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); ( { __cpp2rust_copied_5 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(other.with(|__s| __s . header_ .clone()) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, compare_).write(other.with(|__s| __s . compare_ ) ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__reset ( LvalueRef::bind((other ).clone()) , ) } ) ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . header_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_::constructor_2(__v.as_pointer(), ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__lower_bound_79_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ > , ) { let this = this.const_cast(); ( { __cpp2rust_delete_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if ( { __cpp2rust_same_allocator_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ > = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) } ) )) ;
;
;
'loop_: while { temporary!(__tmp_0: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! ( ( { temporary!(__tmp_0 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::end_21 ( LvalueRef::bind((other ).clone()) , ) } ) ))); operator_eq_16 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) ) } { 'for_body: { { temporary!(__tmp_1: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::end_21 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__new_75_struct_std_pair_const_class_std_basic_string_char___class_std_vector_class_std_function_void__const_class_std_basic_string_char__ref______ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left = ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ;
link = if left { link .with(|__s| __s . left .clone()) } else { link .with(|__s| __s . right .clone()) } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone())  }) { return parent ;
} previous = ( { __cpp2rust_tree_previous_11 ( (parent ).clone() , ) } ) ;
} return if ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__key ( previous , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = this.as_pointer(); let mut left : bool = ( ({ (parent ).clone() } == { this .with(|__s| __s . header_ .clone())  }) ) || ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__key ( (parent ).clone() , ) } ) ).const_cast() ) , ) } ) ) ;
;
;
( { __cpp2rust_tree_insert_15 ( this .with(|__s| __s . header_ .clone()) , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::lower_bound_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_____::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) } ) ).const_cast() ) , ) } ) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) } ) ;
__return .write ( (Rc::new(RefCell::new(((position ).clone()))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) } ) ))), Rc::new(RefCell::new((true )))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { let this = this.as_pointer(); { return { temporary!(__tmp_2: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));((*((*temporary!(__tmp_2, ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_2.as_pointer() , node , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . header_ .clone()) , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__destroy ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . right .clone()) , ) } ) ;
let mut left : Ptr< std___cpp2rust_tree_link > = link .with(|__s| __s . left .clone()) ;
;
;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base))) , ) } ) ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_vector_class_std_function_void__const_class_std_basic_string_char__ref_______ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______, __base))) , value) ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( from .with(|__s| __s . red ) ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__copy ( LvalueRef::bind(this.clone()) , from .with(|__s| __s . right .clone()) , (link ).clone() , ) } ) ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = from .with(|__s| __s . left .clone()) ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if ( other.with(|__s| __s . size_ ) == 0_usize ) { ;
return ;
;
} let __rhs = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__copy ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , this .with(|__s| __s . header_ .clone()) , ) } ) ;
field!(this .with(|__s| __s . header_ .clone()) , parent) .write( __rhs ) ;
field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , left) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . left .clone()) .with(|__s| __s . left .clone()) ) ;
} field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ) ;
'loop_: while ! ( ( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ).is_null() ) { field!(this .with(|__s| __s . header_ .clone()) , right) .write( this .with(|__s| __s . header_ .clone()) .with(|__s| __s . right .clone()) .with(|__s| __s . right .clone()) ) ;
} field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
} fn __new_75_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.const_cast(); return ( { __cpp2rust_new_node_1 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , LvalueRef ::bind ( (args_1 ).clone() ) , ) } ) ;
} fn __new_75_const_struct_std_pair_const_class_std_basic_string_char___class_std_vector_class_std_function_void__const_class_std_basic_string_char__ref_______ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ > { let this = this.const_cast(); let args = args.const_cast(); return ( { __cpp2rust_new_node_2 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __new_75_struct_std_pair_const_class_std_basic_string_char___class_std_vector_class_std_function_void__const_class_std_basic_string_char__ref______ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______ > { let this = this.const_cast(); let args = args.as_pointer(); return ( { __cpp2rust_new_node_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __lower_bound_79_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( ( { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) { bound = (link ).clone() ;
link = link .with(|__s| __s . left .clone()) ;
} else { link = link .with(|__s| __s . right .clone()) ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__destroy ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . header_ .clone()) .with(|__s| __s . parent .clone()) , ) } ) ;
this .with(|__s| __s . header_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
( { __cpp2rust_copy_allocator_9 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
if ( { __cpp2rust_takes_memory_7 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) { ( { __cpp2rust_move_allocator_8 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) } ) ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else { ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} field!(this , compare_) .write( other.with(|__s| __s . compare_ ) ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___std_vector_std_function_void__const_std_basic_string_char__ref_____value_compare
{
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___std_vector_std_function_void__const_std_basic_string_char__ref_____value_compare { }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_> for std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ {  fn upcast(__p: Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ > ) -> Ptr< std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______> for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ {  fn downcast(__p: Ptr< std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_ > ) -> Ptr< std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______>(offset_of_field!(std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______, __base))) } }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ { pub  fn constructor_1(this: Ptr<Self>, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::constructor_1(field_ptr!(this, __base)) ;
} pub fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> > { let this = this.as_pointer(); let key = key.const_cast(); return LvalueRef ::bind ( { temporary!(__tmp_4: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(( * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(((*((*temporary!(__tmp_4, ( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::try_emplace_8 ( LvalueRef::bind(this.clone()) , __tmp_4.as_pointer() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ) .upgrade().deref()) ).0.borrow()) ).clone())))) , ) } ) .upgrade().deref() ) ).1 .as_pointer() } ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub fn try_emplace_8 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_>, Value<bool>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast(); ( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::__try_emplace_12_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , __return.clone() , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
return ;
;
} fn __try_emplace_12_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_>, Value<bool>) > , key: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::lower_bound_58 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) ))), Rc::new(RefCell::new((false )))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_5: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new((( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() , ( { temporary!(__tmp_5 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref________true_::__new_75_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_5.as_pointer() ) , LvalueRef ::bind ( (key ).clone() ) , ) } ) , ) } ) ))), Rc::new(RefCell::new((true )))) } ) ;
return ;
;
} }
impl std_shared_ptr_std_function_int_____ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_function_int____>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(
            ({
                std_shared_ptr_std_function_int_____::__new_block_40_class_std_function_int__void__(
                    (p).clone(),
                    FalseType,
                )
            }),
        );
        ({
            std_shared_ptr_std_function_int_____::__share_this_44_class_std_function_int__void__(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_function_int_____ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_function_int____>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_function_int_____ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<std_function_int____> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    fn __new_block_40_class_std_function_int__void__(
        mut p: Ptr<std_function_int____>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_function_int_____  as ZeroInitialization>::zero_init()); std___pointer_block_std_function_int_____::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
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
    fn __share_43_class_std_function_int__void___struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_function_int____>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std_function_int__void__(
        this: LvalueRef<Self>,
        mut p: Ptr<std_function_int____>,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std_function_int_____::__share_43_class_std_function_int__void___struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std_function_int_____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_std_function_double_____ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<std_function_double____>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(( { std_shared_ptr_std_function_double_____::__new_block_40_class_std_function_double__void__ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std_function_double_____::__share_this_44_class_std_function_double__void__ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_function_double_____ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<std_function_double____>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_function_double_____ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<std_function_double____> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    fn __new_block_40_class_std_function_double__void__(
        mut p: Ptr<std_function_double____>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_function_double_____  as ZeroInitialization>::zero_init()); std___pointer_block_std_function_double_____::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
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
    fn __share_43_class_std_function_double__void___struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<std_function_double____>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std_function_double__void__(
        this: LvalueRef<Self>,
        mut p: Ptr<std_function_double____>,
    ) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std_function_double_____::__share_43_class_std_function_double__void___struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std_function_double_____ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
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
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(__p.clone()));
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
impl Polymorphic for std___control_block {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___control_block>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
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
            field!(block, uses).write((block.with(|__s| __s.uses) + 1_i64));
        }
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write((block.with(|__s| __s.uses) - 1_i64));
            if (block.with(|__s| __s.uses) == 0_i64) {
                ({ std___control_block::dispose_virtual(LvalueRef::bind((block).clone())) });
                ({ std___control_block::release_weak((block).clone()) });
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) + 1_i64));
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) - 1_i64));
            if (block.with(|__s| __s.weak_uses) == 0_i64) {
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
        field!(this, uses).write(_a0.with(|__s| __s.uses));
        field!(this, weak_uses).write(_a0.with(|__s| __s.weak_uses));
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
pub struct std___pointer_block_std_function_int_____ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_function_int____>,
}
impl std___pointer_block_std_function_int_____ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_function_int_____>(
            c"St15__pointer_blockISt8functionIFivEEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_function_int_____>(
                offset_of_field!(std___pointer_block_std_function_int_____, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_function_int_____>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_function_int_____>(
                offset_of_field!(std___pointer_block_std_function_int_____, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_function_int_____>(
                offset_of_field!(std___pointer_block_std_function_int_____, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_function_int_____::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_std_function_int_____>(
                    offset_of_field!(std___pointer_block_std_function_int_____, __base),
                ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_std_function_int_____>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_function_int_____ {
    fn upcast(__p: Ptr<std___pointer_block_std_function_int_____>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std_function_int_____> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_std_function_int_____> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std_function_int_____>(offset_of_field!(
                std___pointer_block_std_function_int_____,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_std_function_int_____ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_std_function_int_____>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_std_function_int_____ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_function_int_____>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_function_int_____ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std_function_int_____>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_function_int_____ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_function_int____>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_function_int_____::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_function_int_____>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_function_int_____::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_function_int_____>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_function_int_____::__VTABLE_0,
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
pub struct std___pointer_block_std_function_double_____ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<std_function_double____>,
}
impl std___pointer_block_std_function_double_____ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_function_double_____>(
            c"St15__pointer_blockISt8functionIFdvEEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_function_double_____>(
                offset_of_field!(std___pointer_block_std_function_double_____, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_function_double_____>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_function_double_____>(
                offset_of_field!(std___pointer_block_std_function_double_____, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_function_double_____>(
                offset_of_field!(std___pointer_block_std_function_double_____, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_function_double_____::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_std_function_double_____>(
                    offset_of_field!(std___pointer_block_std_function_double_____, __base),
                ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_std_function_double_____>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_function_double_____ {
    fn upcast(__p: Ptr<std___pointer_block_std_function_double_____>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std_function_double_____> for std___control_block {
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___pointer_block_std_function_double_____> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std_function_double_____>(offset_of_field!(
                std___pointer_block_std_function_double_____,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_std_function_double_____ {
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<std___pointer_block_std_function_double_____>,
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
impl std___pointer_block_std_function_double_____ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_function_double_____>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_function_double_____ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std_function_double_____>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_function_double_____ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<std_function_double____>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_function_double_____::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_function_double_____>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_function_double_____::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std___pointer_block_std_function_double_____>,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_function_double_____::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_std_function_int_____ {}
impl std_shared_ptr_std_function_double_____ {}
pub fn make_shared_17(
    __return: Ptr<std_shared_ptr_std_function_int_____>,
    args: RvalueRef<FnPtr<fn() -> i32>>,
) {
    let args = args.as_pointer();
    let mut p: Ptr<std_function_int____> = {
        let __p = Ptr::alloc(<std_function_int____ as ZeroInitialization>::zero_init());
        std_function_int____::constructor_5_1(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
    std_shared_ptr_std_function_int_____::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_18(
    __return: Ptr<std_shared_ptr_std_function_double_____>,
    args: RvalueRef<FnPtr<fn() -> f64>>,
) {
    let args = args.as_pointer();
    let mut p: Ptr<std_function_double____> = {
        let __p = Ptr::alloc(<std_function_double____ as ZeroInitialization>::zero_init());
        std_function_double____::constructor_5_1(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
    std_shared_ptr_std_function_double_____::constructor_3_1(__return.clone(), (p).clone());
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Holder_L__In {
    #[offset(0)]
    pub k: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Holder_L_ {
    #[offset(0)]
    #[byte_size(1)]
    pub v: L_19,
    #[offset(4)]
    #[byte_size(4)]
    pub in_: Holder_L__In,
}
impl Holder_L_ {
    pub fn who(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({ L_19::name(LvalueRef::bind(field_ptr!(this, v)), __return.clone()) });
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Holder_L__In_2 {
    #[offset(0)]
    pub k: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Holder_L__2 {
    #[offset(0)]
    #[byte_size(1)]
    pub v: L_20,
    #[offset(4)]
    #[byte_size(4)]
    pub in_: Holder_L__In_2,
}
impl Holder_L__2 {
    pub fn who(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({ L_20::name(LvalueRef::bind(field_ptr!(this, v)), __return.clone()) });
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Holder_L__In_3 {
    #[offset(0)]
    pub k: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Holder_L__3 {
    #[offset(0)]
    #[byte_size(4)]
    pub v: L_21,
    #[offset(4)]
    #[byte_size(4)]
    pub in_: Holder_L__In_3,
}
impl Holder_L__3 {
    pub fn who(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({ L_21::name(LvalueRef::bind(field_ptr!(this, v)), __return.clone()) });
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Holder_L__In_4 {
    #[offset(0)]
    pub k: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Holder_L__4 {
    #[offset(0)]
    #[byte_size(8)]
    pub v: L_22,
    #[offset(8)]
    #[byte_size(4)]
    pub in_: Holder_L__In_4,
}
impl Holder_L__4 {
    pub fn who(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        ({ L_22::name(LvalueRef::bind(field_ptr!(this, v)), __return.clone()) });
        return;
    }
}
pub fn f_23(__return: Ptr<Vec<i8>>) {
    let h: Value<Holder_L__3> = Rc::new(RefCell::new(<Holder_L__3>::default()));
    (*h.borrow_mut()).in_.k = 3;
    object!(mut v, (CxxVector<L_21>), |v| CxxVector::construct(
        (v),
        ((2_usize),)
    ));
    __return .write ( { temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = ({ let __v: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { Holder_L__3::who ( LvalueRef::bind(h .as_pointer() ) , __v.as_pointer() , ) } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ); __s.append_chars(((*temporary!(__tmp_7 = Rc::new(RefCell::new((( ( ( { (*h.borrow()) . in_ . k  } as usize ) ) . wrapping_add ( (v ).size() ) as u64 ) ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) ).chars()); __s} } ) ;
    return;
}
pub fn f_24(__return: Ptr<Vec<i8>>) {
    let h: Value<Holder_L__4> = Rc::new(RefCell::new(<Holder_L__4>::default()));
    (*h.borrow_mut()).in_.k = 3;
    object!(mut v, (CxxVector<L_22>), |v| CxxVector::construct(
        (v),
        ((2_usize),)
    ));
    __return .write ( { temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = ({ let __v: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { Holder_L__4::who ( LvalueRef::bind(h .as_pointer() ) , __v.as_pointer() , ) } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ); __s.append_chars(((*temporary!(__tmp_9 = Rc::new(RefCell::new((( ( ( { (*h.borrow()) . in_ . k  } as usize ) ) . wrapping_add ( (v ).size() ) as u64 ) ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) ).chars()); __s} } ) ;
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct L_21 {
    #[offset(0)]
    pub x: i32,
}
impl L_21 {
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"f" ) ).to_c_bytes(); __s.extend_from_slice((&(*temporary!(__tmp_6 = Rc::new(RefCell::new((( ::std::mem::size_of::<i32>() as u64 ) ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) )); __s} } ) ;
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct L_22 {
    #[offset(0)]
    pub x: f64,
}
impl L_22 {
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return .write ( { temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));{let mut __s = (Ptr::<i8 >::from_string_literal(b"f" ) ).to_c_bytes(); __s.extend_from_slice((&(*temporary!(__tmp_8 = Rc::new(RefCell::new((( ::std::mem::size_of::<f64>() as u64 ) ).format_into(&mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as i8).chain([0]).collect::<Vec<_>>() ))) .upgrade().deref()) )); __s} } ) ;
        return;
    }
}
pub fn g_25(__return: Ptr<Vec<i8>>) {
    {
        temporary!(__tmp_10: Value<Holder_L_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            Holder_L_::who(
                LvalueRef::bind(temporary!(
                    __tmp_10 = Rc::new(RefCell::new(<Holder_L_>::default()))
                )),
                __return.clone(),
            )
        })
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct L_19 {}
impl L_19 {
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"g")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct L_20 {}
impl L_20 {
    pub fn name(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"anon")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Ev { #[offset(0)] #[byte_size(24)] pub h : std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ , }
impl Ev {
    pub fn fire(this: LvalueRef<Self>, n: LvalueRef<Const<Vec<i8>>>, a: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let n = n.const_cast();
        let a = a.const_cast();
        {
            let __range1 : Ptr< CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> > = (( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ :: operator_index_3 ( LvalueRef::bind(field_ptr!(this , h) ) , LvalueRef ::bind ( (n ).clone() ) , ) } ) ).as_pointer() ;
            let __begin1 : Value<RandomAccessIterator<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> > = Rc::new(RefCell::new(((*__range1.upgrade().deref()) ).begin() )) ;
            let __end1 : Value<RandomAccessIterator<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__> > = Rc::new(RefCell::new(((*__range1.upgrade().deref()) ).end() )) ;
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let f : Ptr< std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ > = (Indirection::indirection((__begin1 .as_pointer() ).bind_lvalue_const())).as_pointer() ;
                std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ :: operator_call ( LvalueRef::bind((f ).clone()) , LvalueRef ::bind ( (a ).clone() ) , ) ;
            }
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::constructor_1(field_ptr!(this, h)) ;
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Ev>>) {
        let _a0 = _a0.const_cast();
        std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::constructor_3(field_ptr!(this, h), LvalueRef::bind(field_ptr!(_a0 , h) )) ;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Ev>) {
        let _a0 = _a0.as_pointer();
        std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______::constructor_4(field_ptr!(this, h), RvalueRef::bind(field_ptr!(_a0 , h) )) ;
    }
    pub fn on_1_class__lambda_at_local_types_of_template_instances_cpp_88_13_(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<i8>>>,
        f: FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>,
    ) {
        let this = this.as_pointer();
        let n = n.const_cast();
        let f: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(f));
        {
            temporary!(__tmp_12: Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(((( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ :: operator_index_3 ( LvalueRef::bind(field_ptr!(this , h) ) , LvalueRef ::bind ( (n ).clone() ) , ) } ) ).as_pointer() ).bind_lvalue(), (temporary!(__tmp_11, std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_5_3(__tmp_11.as_pointer(), RvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(lambda! ( { let f : Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new((*f.borrow()) .copy_from() )) ;
} , | a: LvalueRef<Const<Vec<i8> >>, | { let a = a.const_cast(); ( { (*f.borrow()) .call ( LvalueRef ::bind ( (a ).clone() ) , ) } ) ;
} ) ))) )) )).bind_rvalue())
        };
    }
    pub fn on_1_class__lambda_at_local_types_of_template_instances_cpp_89_13_(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<i8>>>,
        f: FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>,
    ) {
        let this = this.as_pointer();
        let n = n.const_cast();
        let f: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(f));
        {
            temporary!(__tmp_14: Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_13: Value<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(((( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ :: operator_index_3 ( LvalueRef::bind(field_ptr!(this , h) ) , LvalueRef ::bind ( (n ).clone() ) , ) } ) ).as_pointer() ).bind_lvalue(), (temporary!(__tmp_13, std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_5_4(__tmp_13.as_pointer(), RvalueRef::bind(temporary!(__tmp_14 = Rc::new(RefCell::new(lambda! ( { let f : Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new((*f.borrow()) .copy_from() )) ;
} , | a: LvalueRef<Const<Vec<i8> >>, | { let a = a.const_cast(); ( { (*f.borrow()) .call ( LvalueRef ::bind ( (a ).clone() ) , ) } ) ;
} ) ))) )) )).bind_rvalue())
        };
    }
    pub fn on_1_class__lambda_at_local_types_of_template_instances_cpp_47_11_(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<i8>>>,
        f: FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>,
    ) {
        let this = this.as_pointer();
        let n = n.const_cast();
        let f: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(f));
        {
            temporary!(__tmp_16: Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_15: Value<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(((( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ :: operator_index_3 ( LvalueRef::bind(field_ptr!(this , h) ) , LvalueRef ::bind ( (n ).clone() ) , ) } ) ).as_pointer() ).bind_lvalue(), (temporary!(__tmp_15, std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_5_1(__tmp_15.as_pointer(), RvalueRef::bind(temporary!(__tmp_16 = Rc::new(RefCell::new(lambda! ( { let f : Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new((*f.borrow()) .copy_from() )) ;
} , | a: LvalueRef<Const<Vec<i8> >>, | { let a = a.const_cast(); ( { (*f.borrow()) .call ( LvalueRef ::bind ( (a ).clone() ) , ) } ) ;
} ) ))) )) )).bind_rvalue())
        };
    }
    pub fn on_1_class__lambda_at_local_types_of_template_instances_cpp_47_11__2(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<i8>>>,
        f: FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>,
    ) {
        let this = this.as_pointer();
        let n = n.const_cast();
        let f: Value<FnPtr<fn(LvalueRef<Const<Vec<i8>>>)>> = Rc::new(RefCell::new(f));
        {
            temporary!(__tmp_18: Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_17: Value<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::push_back(((( { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref______std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______ :: operator_index_3 ( LvalueRef::bind(field_ptr!(this , h) ) , LvalueRef ::bind ( (n ).clone() ) , ) } ) ).as_pointer() ).bind_lvalue(), (temporary!(__tmp_17, std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_5_2(__tmp_17.as_pointer(), RvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(lambda! ( { let f : Value<FnPtr<fn(LvalueRef<Const<Vec<i8> >>,)> > = Rc::new(RefCell::new((*f.borrow()) .copy_from() )) ;
} , | a: LvalueRef<Const<Vec<i8> >>, | { let a = a.const_cast(); ( { (*f.borrow()) .call ( LvalueRef ::bind ( (a ).clone() ) , ) } ) ;
} ) ))) )) )).bind_rvalue())
        };
    }
    pub fn bind_2_struct_A(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<i8>>>,
        o: Ptr<A>,
        m: MemberFunctionPointer<FnPtr<fn(LvalueRef<A>, LvalueRef<Const<Vec<i8>>>)>>,
    ) {
        let this = this.as_pointer();
        let n = n.const_cast();
        let o: Value<Ptr<A>> = Rc::new(RefCell::new(o));
        let m: Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<A>, LvalueRef<Const<Vec<i8>>>)>>> =
            Rc::new(RefCell::new(m));
        ({
            Ev::on_1_class__lambda_at_local_types_of_template_instances_cpp_47_11_(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((n).clone()),
                {
                    lambda!(
                        {
                            let o: Value<Ptr<A>> = Rc::new(RefCell::new((*o.borrow()).clone()));
                            let m: Value<
                                MemberFunctionPointer<
                                    FnPtr<fn(LvalueRef<A>, LvalueRef<Const<Vec<i8>>>)>,
                                >,
                            > = Rc::new(RefCell::new((*m.borrow()).clone()));
                        },
                        |a: LvalueRef<Const<Vec<i8>>>| {
                            let a = a.const_cast();
                            ({
                                (*m.borrow()).call(
                                    LvalueRef::bind({ (*o.borrow()).clone() }),
                                    LvalueRef::bind((a).clone()),
                                )
                            });
                        }
                    )
                },
            )
        });
    }
    pub fn bind_2_struct_B(
        this: LvalueRef<Self>,
        n: LvalueRef<Const<Vec<i8>>>,
        o: Ptr<B>,
        m: MemberFunctionPointer<FnPtr<fn(LvalueRef<B>, LvalueRef<Const<Vec<i8>>>)>>,
    ) {
        let this = this.as_pointer();
        let n = n.const_cast();
        let o: Value<Ptr<B>> = Rc::new(RefCell::new(o));
        let m: Value<MemberFunctionPointer<FnPtr<fn(LvalueRef<B>, LvalueRef<Const<Vec<i8>>>)>>> =
            Rc::new(RefCell::new(m));
        ({
            Ev::on_1_class__lambda_at_local_types_of_template_instances_cpp_47_11__2(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((n).clone()),
                {
                    lambda!(
                        {
                            let o: Value<Ptr<B>> = Rc::new(RefCell::new((*o.borrow()).clone()));
                            let m: Value<
                                MemberFunctionPointer<
                                    FnPtr<fn(LvalueRef<B>, LvalueRef<Const<Vec<i8>>>)>,
                                >,
                            > = Rc::new(RefCell::new((*m.borrow()).clone()));
                        },
                        |a: LvalueRef<Const<Vec<i8>>>| {
                            let a = a.const_cast();
                            ({
                                (*m.borrow()).call(
                                    LvalueRef::bind({ (*o.borrow()).clone() }),
                                    LvalueRef::bind((a).clone()),
                                )
                            });
                        }
                    )
                },
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub n: i32,
}
impl A {
    pub fn hit(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let s = s.const_cast();
        field!(this, n).write({
            ((this.with(|__s| __s.n) as usize).wrapping_add(((*s.upgrade().deref()).len() - 1)))
                as i32
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for A {
    fn default() -> Self {
        { A { n: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct B {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl B {
    pub fn hit(this: LvalueRef<Self>, x: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let x = x.const_cast();
        {
            let mut __tmp_19 = { (*x.upgrade().deref()).clone() };
            field!(this, s).with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_19).chars()));
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(vec![0]);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Apply_2_ {}
impl Apply_2_ {
    pub fn run_1_class__lambda_at_local_types_of_template_instances_cpp_93_30_(
        f: FnPtr<fn(i32) -> i32>,
    ) -> i32 {
        let f: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(f));
        return ({ (*f.borrow()).call(2) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Apply_3_ {}
impl Apply_3_ {
    pub fn run_1_class__lambda_at_local_types_of_template_instances_cpp_94_30_(
        f: FnPtr<Generic>,
    ) -> i32 {
        let f: Value<FnPtr<Generic>> = Rc::new(RefCell::new(f));
        return ({ (*f.borrow()).spec::<fn(i32) -> i32>(0).call(3) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Pair2_long__1__2_ {}
impl Pair2_long__1__2_ {
    pub fn get() -> i64 {
        return (1_i64 + 2_i64);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Pair2_char___a_____x01__ {}
impl Pair2_char___a_____x01__ {
    pub fn get() -> i8 {
        return (((('a' as i8) as i32) + (('\x01' as i8) as i32)) as i8);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Reg {}
impl Reg {
    pub fn call_1_targ(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return ({ (FnPtr::<fn(i32) -> i32>::new(dbl_26)).call(x) });
    }
    pub fn call_1_targ_2(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return ({ (FnPtr::<fn(i32) -> i32>::new(neg_27)).call(x) });
    }
    pub fn s_2_targ(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        __return.write({
            let mut __bytes = (P1_28.with(|v| v.decay())).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
    pub fn s_2_targ_2(this: LvalueRef<Self>, __return: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        __return.write({
            let mut __bytes = (P2_29.with(|v| v.decay())).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        return;
    }
}
pub fn dbl_26(mut x: i32) -> i32 {
    return (2 * x);
}
pub fn neg_27(mut x: i32) -> i32 {
    return -x;
}
libcc2rs::shared_static!(
    pub static P1_28: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"p1\0")));
);
libcc2rs::shared_static!(
    pub static P2_29: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"p2\0")));
);
pub fn counter_30(__return: Ptr<std_shared_ptr_std_function_int_____>) {
    {
        temporary!(__tmp_20: Value<FnPtr<fn() -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_20 = Rc::new(RefCell::new(lambda!(
                    {
                        let c: Value<i32> = Rc::new(RefCell::new(0_i32));
                    },
                    || -> i32 {
                        return {
                            (*c.borrow_mut()) += 1;
                            (*c.borrow())
                        };
                    }
                )))
            );
            make_shared_17(__return.clone(), RvalueRef::bind(__tmp_20.as_pointer()))
        })
    };
    return;
}
pub fn counter_31(__return: Ptr<std_shared_ptr_std_function_double_____>) {
    {
        temporary!(__tmp_21: Value<FnPtr<fn() -> f64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_21 = Rc::new(RefCell::new(lambda!(
                    {
                        let c: Value<f64> = Rc::new(RefCell::new(0_f64));
                    },
                    || -> f64 {
                        return {
                            (*c.borrow_mut()) += 1_f64;
                            (*c.borrow())
                        };
                    }
                )))
            );
            make_shared_18(__return.clone(), RvalueRef::bind(__tmp_21.as_pointer()))
        })
    };
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_29: Value<Holder_L__2 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        {
                            let mut __tmp_25 = {
                                {
                                    let __v: Value<Vec<i8>> =
                                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                    ({ f_23(__v.as_pointer()) });
                                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                                }
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&__tmp_25)))
                            });
                            libcc2rs::cout()
                        },
                        {
                            {
                                let __v: Value<Vec<i8>> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                ({ f_24(__v.as_pointer()) });
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            }
                        },
                    ) {
                        (__tmp_24, mut __tmp_26) => {
                            __tmp_24.with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&__tmp_26)))
                            });
                            (__tmp_24).clone()
                        }
                    },
                    {
                        {
                            let __v: Value<Vec<i8>> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            ({ g_25(__v.as_pointer()) });
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        }
                    },
                ) {
                    (__tmp_23, mut __tmp_27) => {
                        __tmp_23
                            .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_27))));
                        (__tmp_23).clone()
                    }
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            Holder_L__2::who(
                                LvalueRef::bind(temporary!(
                                    __tmp_29 = Rc::new(RefCell::new(<Holder_L__2>::default()))
                                )),
                                __v.as_pointer(),
                            )
                        });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_22, mut __tmp_28) => {
                    __tmp_22.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_28))));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(e, Ev::constructor_1());
    let a: Value<A> = Rc::new(RefCell::new(<A>::default()));
    object!(b, B::constructor_1());
    {
        temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_30 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            Ev::bind_2_struct_A(
                LvalueRef::bind(e.as_pointer()),
                LvalueRef::bind(__tmp_30.as_pointer()),
                (a.as_pointer()),
                MemberFunctionPointer::new(
                    FnPtr::<fn(LvalueRef<A>, LvalueRef<Const<Vec<i8>>>)>::new(A::hit),
                ),
            )
        })
    };
    {
        temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_31 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            Ev::bind_2_struct_B(
                LvalueRef::bind(e.as_pointer()),
                LvalueRef::bind(__tmp_31.as_pointer()),
                (b.as_pointer()),
                MemberFunctionPointer::new(
                    FnPtr::<fn(LvalueRef<B>, LvalueRef<Const<Vec<i8>>>)>::new(B::hit),
                ),
            )
        })
    };
    let z: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_32: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_32 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            Ev::on_1_class__lambda_at_local_types_of_template_instances_cpp_88_13_(
                LvalueRef::bind(e.as_pointer()),
                LvalueRef::bind(__tmp_32.as_pointer()),
                lambda!(
                    {
                        let z: Ptr<i32> = z.as_pointer();
                    },
                    |_a0: LvalueRef<Const<Vec<i8>>>| {
                        let _a0 = _a0.const_cast();
                        z.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                    }
                ),
            )
        })
    };
    {
        temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_33 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            Ev::on_1_class__lambda_at_local_types_of_template_instances_cpp_89_13_(
                LvalueRef::bind(e.as_pointer()),
                LvalueRef::bind(__tmp_33.as_pointer()),
                lambda!(
                    {
                        let z: Ptr<i32> = z.as_pointer();
                    },
                    |s: LvalueRef<Const<Vec<i8>>>| {
                        let s = s.const_cast();
                        {
                            let __rhs = ((((index!(s, 0_usize).read()) as i32)
                                == (('h' as i8) as i32))
                                as i32);
                            z.with_mut(|__v| *__v = *__v + __rhs)
                        };
                    }
                ),
            )
        })
    };
    {
        temporary!(__tmp_34: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_34 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            temporary!(
                __tmp_35 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"hey")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            Ev::fire(
                LvalueRef::bind(e.as_pointer()),
                LvalueRef::bind(__tmp_34.as_pointer()),
                LvalueRef::bind(__tmp_35.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_36: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_36 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            temporary!(
                __tmp_37 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"yo")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            Ev::fire(
                LvalueRef::bind(e.as_pointer()),
                LvalueRef::bind(__tmp_36.as_pointer()),
                LvalueRef::bind(__tmp_37.as_pointer()),
            )
        })
    };
    {
        {
            {
                {
                    let mut __tmp_38 = { { (*a.borrow()).n } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_38)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*b.borrow()).s)))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(({ (*z.borrow()) })));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_42 = {
                            ({
                                Apply_2_::run_1_class__lambda_at_local_types_of_template_instances_cpp_93_30_ ( FnPtr::<fn(i32 ,) -> i32 >::new ( | mut x : i32 , | -> i32 { { return ( x * 2 ) ;
} } ) , )
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_42)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            Apply_3_::run_1_class__lambda_at_local_types_of_template_instances_cpp_94_30_ ( lambda! ( Generic , { } , | mut x : i32 , | -> i32 { return ( x + 1 ) ;
} ) , )
                        })
                    },
                ) {
                    (__tmp_41, mut __tmp_43) => {
                        __tmp_41.with_mut(|__v: &mut Stream| __v.put((__tmp_43)));
                        (__tmp_41).clone()
                    }
                },
                { ({ Pair2_long__1__2_::get() }) },
            ) {
                (__tmp_40, mut __tmp_44) => {
                    __tmp_40.with_mut(|__v: &mut Stream| __v.put((__tmp_44)));
                    (__tmp_40).clone()
                }
            },
            { ({ Pair2_char___a_____x01__::get() }) },
        ) {
            (__tmp_39, mut __tmp_45) => {
                __tmp_39.with_mut(|__v: &mut Stream| __v.put((__tmp_45)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let r: Value<Reg> = Rc::new(RefCell::new(<Reg>::default()));
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_49 =
                            { ({ Reg::call_1_targ(LvalueRef::bind(r.as_pointer()), 4) }) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_49)));
                        libcc2rs::cout()
                    },
                    { ({ Reg::call_1_targ_2(LvalueRef::bind(r.as_pointer()), 4) }) },
                ) {
                    (__tmp_48, mut __tmp_50) => {
                        __tmp_48.with_mut(|__v: &mut Stream| __v.put((__tmp_50)));
                        (__tmp_48).clone()
                    }
                },
                {
                    {
                        let __v: Value<Vec<i8>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({ Reg::s_2_targ(LvalueRef::bind(r.as_pointer()), __v.as_pointer()) });
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    }
                },
            ) {
                (__tmp_47, mut __tmp_51) => {
                    __tmp_47.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_51))));
                    (__tmp_47).clone()
                }
            },
            {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({ Reg::s_2_targ_2(LvalueRef::bind(r.as_pointer()), __v.as_pointer()) });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            },
        ) {
            (__tmp_46, mut __tmp_52) => {
                __tmp_46.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_52))));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(c, (std_shared_ptr_std_function_int_____), |c| ({
        counter_30(c.clone())
    }));
    object!(d, (std_shared_ptr_std_function_double_____), |d| ({
        counter_31(d.clone())
    }));
    std_function_int____::operator_call(LvalueRef::bind(
        (({
            std_shared_ptr_std_function_int_____::operator_deref(LvalueRef::bind(c.as_pointer()))
        })
        .as_pointer()),
    ));
    {
        match (
            {
                let mut __tmp_54 = {
                    ({
                        std_function_int____::operator_call(LvalueRef::bind(
                            (({
                                std_shared_ptr_std_function_int_____::operator_deref(
                                    LvalueRef::bind(c.as_pointer()),
                                )
                            })
                            .as_pointer()),
                        ))
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_54)));
                libcc2rs::cout()
            },
            {
                ({
                    std_function_double____::operator_call(LvalueRef::bind(
                        (({
                            std_shared_ptr_std_function_double_____::operator_deref(
                                LvalueRef::bind(d.as_pointer()),
                            )
                        })
                        .as_pointer()),
                    ))
                })
            },
        ) {
            (__tmp_53, mut __tmp_55) => {
                __tmp_53.with_mut(|__v: &mut Stream| __v.put((__tmp_55)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn type_info_of_0(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_32> = (*first_33.with(Value::clone).borrow()).clone();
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
        let __p = Ptr::alloc(<Node_32 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_33.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_33.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!((*first_33.with(Value::clone).borrow()), info));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_32 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_32>,
}
libcc2rs::shared_static!(
    static first_33: Value<Ptr<Node_32>> = Rc::new(RefCell::new(Ptr::<Node_32>::null()));
);
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<CxxVector<std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__>>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<()> for L_21 {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<()> for L_22 {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_4(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_vector_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref____std_allocator_std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref_______false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::constructor_3(__return.clone(), LvalueRef::bind((args ).clone() )) ;
} }
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_function_double____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_double____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_double____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_double____::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_int____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int____::move_assign is never defined")
    }
}
impl CopyAssignable for std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::copy_assign is never defined") } }
impl MoveAssignable for std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_function_void__const_std_basic_string_char__std_char_traits_char___std_allocator_char___ref__::move_assign is never defined") } }
impl CopyAssignable for std_shared_ptr_std_function_double_____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_function_double_____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_std_function_double_____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_function_double_____::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_std_function_int_____ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_function_int_____::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_std_function_int_____ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_function_int_____::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = P1_28.with(|_| ());
    let _ = P2_29.with(|_| ());
}
