extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_intarrarr_ {}
impl std_default_delete_intarrarr_ {
    pub fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_ {}
impl std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_ {
    pub fn operator_call_3_class_std_unique_ptr_intarrarr_(
        this: LvalueRef<Const<Self>>,
        mut p: Ptr<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    ) {
        let this = this.const_cast();
        const _: () = assert!(8usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                for __i in (0..__p.len()).rev() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
                }
                __p.delete();
            }
        };
    }
}
impl std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_ { pub  fn constructor_4_1(this: Ptr<Self>, mut p: Ptr< std_unique_ptr_intarrarr__std_default_delete_intarrarr__ > , _a1: LvalueRef<std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_ >, _a2: TrueType , ) { let _a1 = _a1.as_pointer(); let _a2 : Value<TrueType >  = Rc::new(RefCell::new(_a2)) ;
field!(this, pointer_).write((p ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
}
impl std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_ { pub  fn constructor_2(this: Ptr<Self>, mut p: Ptr< std_unique_ptr_intarrarr__std_default_delete_intarrarr__ > , ) { field!(this, pointer_).write((p ).clone() ); } pub fn __destroy ( this: LvalueRef<Self> , mut p : Ptr< std_unique_ptr_intarrarr__std_default_delete_intarrarr__ > , ) { let this = this.as_pointer(); let deleter : Value<std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_ > = Rc::new(RefCell::new(<std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_ >::default() )) ;
;
;
std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr_ :: operator_call_3_class_std_unique_ptr_intarrarr_ ( LvalueRef::bind(deleter .as_pointer() ) , (p ).clone() , ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_intarrarr_> =
            Rc::new(RefCell::new(<std_default_delete_intarrarr_>::default()));
        std_default_delete_intarrarr_::operator_call_3_int(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_intarrarr__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_).write(
            <std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>::default(),
        );
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field!(field!(this, data_), pointer_)
                .cloned()
                .offset((i) as isize),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    ) -> LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__assign_8_int_ptr_struct_std_default_delete_intarrarr__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_intarrarr__std_default_delete_intarrarr__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ { pub  fn constructor_3_1(this: Ptr<Self>, mut p: Ptr< std_unique_ptr_intarrarr__std_default_delete_intarrarr__ > , ) { std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_::constructor_2(field_ptr!(this, data_), (p ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ { #[offset(0)] #[byte_size(8)] data_ : std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_ , }
impl std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ { pub  fn constructor_6(this: Ptr<Self>, other: RvalueRef<std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >, ) { let other = other.as_pointer(); std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_::constructor_4_1(field_ptr!(this, data_),   { std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef::bind(field_ptr!(other , data_) ), TrueType ) ;
} pub fn operator_index ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__ > { let this = this.const_cast(); return LvalueRef ::bind ( field!(field!(this , data_), pointer_).cloned() . offset ( ( i ) as isize ) ) ;
} pub fn release ( this: LvalueRef<Self> , ) -> Ptr< std_unique_ptr_intarrarr__std_default_delete_intarrarr__ > { let this = this.as_pointer(); let mut p : Ptr< std_unique_ptr_intarrarr__std_default_delete_intarrarr__ > = field!(field!(this , data_), pointer_).cloned() ;
;
;
field!(field!(this , data_), pointer_) .write( Ptr::<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>::null() ) ;
return p ;
} }
impl Destructible for std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(field!(this , data_), pointer_).cloned() ).is_null() ) {   { std___unique_ptr_data_std_unique_ptr_intarrarr__std_default_delete_intarrarr___ptr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , field!(field!(this , data_), pointer_).cloned() , ) }   ;
} field!(field!(this , data_), pointer_) .write( Ptr::<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>::null() ) ;
} }
pub fn make_unique_1(
    __return: Ptr< std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >,
    mut size: usize,
) {
    std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__::constructor_3_1(__return.clone(), { let __n = (size ) as usize; let __p = Ptr::alloc_array((0..__n).map(|_| <std_unique_ptr_intarrarr__std_default_delete_intarrarr__ as ZeroInitialization>::zero_init()).collect::<Box<[std_unique_ptr_intarrarr__std_default_delete_intarrarr__]>>()); for __i in 0..__n { std_unique_ptr_intarrarr__std_default_delete_intarrarr__::construct_1(__p.offset(__i)) ;
} __p } ) ;
    return;
}
pub fn make_unique_2(
    __return: Ptr<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_2(
        __return.clone(),
        Ptr::alloc_array((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()),
    );
    return;
}
pub fn matalloc_3(
    __return: Ptr< std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >,
    mut n: i32,
    mut p: i32,
    mut e: i32,
) {
    let m: Ptr< std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >  = __return.clone();
    {
        make_unique_1(__return.clone(), n as usize)
    };
    let _returned_m = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    {
        let mut i: i32 = 0;
        'loop_: while i < n {
            'for_body: {
                {
                    temporary!(__tmp_0: Value<std_unique_ptr_intarrarr__std_default_delete_intarrarr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(__tmp_0, {
                            make_unique_2(__tmp_0.as_pointer(), p as usize)
                        });
                        assign!(*(  { std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind((m ).clone()) ,   i as usize   , ) }   ).as_pointer()  = RvalueRef(__tmp_0))
                    }
                };
                {
                    let mut j: i32 = 0;
                    'loop_: while j < p {
                        'for_body: {
                            (  { std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind((  { std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind((m ).clone()) ,   i as usize   , ) }   ).as_pointer() ) ,   j as usize   , ) }   ).as_pointer() .write( e ) ;
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    _returned_m.release();
    return;
}
pub fn matmul_4(
    __return: Ptr< std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >,
    m1 : ParameterObject<std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >,
    mut n1: i32,
    mut p1: i32,
    m2 : ParameterObject<std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >,
    mut n2: i32,
    mut p2: i32,
) {
    let m1 = m1.as_pointer();
    let m2 = m2.as_pointer();
    let m3: Ptr< std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ >  = __return.clone();
    {
        matalloc_3(__return.clone(), n1, p2, 0)
    };
    let _returned_m3 = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    {
        let mut i: i32 = 0;
        'loop_: while i < n1 {
            'for_body: {
                {
                    let mut j: i32 = 0;
                    let mut sum: i32 = 0;
                    'loop_: while j < p2 {
                        'for_body: {
                            {
                                let mut k: i32 = 0;
                                'loop_: while k < p1 {
                                    'for_body: {
                                        sum +=   ((  { std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind((  { std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind((m1 ).clone()) ,   i as usize   , ) }   ).as_pointer() ) ,   k as usize   , ) }   ).as_pointer().read()) * ((  { std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind((  { std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind((m2 ).clone()) ,   k as usize   , ) }   ).as_pointer() ) ,   j as usize   , ) }   ).as_pointer().read())   ;
                                    }
                                    k.prefix_inc();
                                }
                            }
                            (  { std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind((  { std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind((m3 ).clone()) ,   i as usize   , ) }   ).as_pointer() ) ,   j as usize   , ) }   ).as_pointer() .write( sum ) ;
                        }
                        j.prefix_inc();
                    }
                }
            }
            i.prefix_inc();
        }
    }
    _returned_m3.release();
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut n: i32 = 1;
    let mut p: i32 = 10;
    object!(m1,  std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  , |m1| ( { matalloc_3 ( m1.clone() , n , p , 1 , ) } ) );
    object!(m2,  std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  , |m2| ( { matalloc_3 ( m2.clone() , p , n , 2 , ) } ) );
    object!(m3,  std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__  , |m3| { temporary!(__tmp_1: Value<std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_2: Value<std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_1, std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__::constructor_6(__tmp_1.as_pointer(), RvalueRef::bind(m1 .as_pointer() )) ); temporary!(__tmp_2, std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__::constructor_6(__tmp_2.as_pointer(), RvalueRef::bind(m2 .as_pointer() )) ); matmul_4 ( m3.clone() , ParameterObject::bind(__tmp_1.as_pointer()) , n , p , ParameterObject::bind(__tmp_2.as_pointer()) , p , n , ) }    });
    assert!(   ((  { std_unique_ptr_intarrarr__std_default_delete_intarrarr__ :: operator_index ( LvalueRef::bind((  { std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ :: operator_index ( LvalueRef::bind(m3 .as_pointer() ) , 0_usize , ) }   ).as_pointer() ) , 0_usize , ) }   ).as_pointer().read()) == 20    );
    return 0;
}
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
pub struct std_in_place_index_t_0_;
impl MoveAssignable for std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_unique_ptr_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__std_default_delete_std_unique_ptr_intarrarr__std_default_delete_intarrarr__arrarr__::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
