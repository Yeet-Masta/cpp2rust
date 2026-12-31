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
pub struct std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___ {}
impl std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<CxxVector<u8>>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((24usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<CxxVector<u8>>,
}
impl std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< CxxVector<u8> > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< CxxVector<u8> > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___ > = Rc::new(RefCell::new(<std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___ >::default() )) ;
;
;
std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char___ :: operator_call ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
impl std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ { pub  fn constructor_3_1(this: Ptr<Self>, mut p: Ptr< CxxVector<u8> > , ) { std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_ , }
impl std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ { pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<CxxVector<u8> > { let this = this.const_cast(); return LvalueRef ::bind ( this .with(|__s| __s . data_ . pointer_ .clone()) ) ;
} }
impl Destructible for std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( this .with(|__s| __s . data_ . pointer_ .clone()) ).is_null() ) { ( { std___unique_ptr_data_std_vector_unsigned_char__std_allocator_unsigned_char___ptr__std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char_____true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , ) } ) ;
} field!(field!(this , data_), pointer_) .write( Ptr::<CxxVector<u8>>::null() ) ;
} }
libcc2rs::shared_static!(
    pub static g_0: Value<CxxVector<u8>> = {
        let __static: Value<CxxVector<u8>> = Rc::new(RefCell::new({
            let __v: Value<CxxVector<u8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CxxVector::construct((__v.as_pointer()), ((3_usize),));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                g_0.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn get_1() -> LvalueRef<CxxVector<u8>> {
    return LvalueRef::bind(g_0.with(|v| v.as_pointer()));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ (*({ get_1() }).as_pointer().upgrade().deref()).element((1_usize)) }).write(4_u8);
    object!(v, std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____::constructor_3_1({ let __p = Ptr::alloc(<CxxVector<u8>  as ZeroInitialization>::zero_init()); CxxVector::construct((__p.clone()), ((3_usize ),)) ;
__p } ));
    ({ (( (*(( { std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ :: operator_deref ( LvalueRef::bind(v .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ) ).element((2_usize )) }) .write( 5_u8 ) ;
    assert!(
        (((({ (*({ get_1() }).as_pointer().upgrade().deref()).element((1_usize)) }).read())
            as i32)
            == 4)
    );
    assert!((( ( ( (({ (( (*(( { std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ :: operator_deref ( LvalueRef::bind(v .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ) ).element((2_usize )) }) .read()) ) as i32 ) == 5 ) ));
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_vector_unsigned_char__std_allocator_unsigned_char____std_default_delete_std_vector_unsigned_char__std_allocator_unsigned_char____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = g_0.with(|_| ());
}
