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
pub struct std_in_place_t {}
thread_local!(
    pub static in_place_0: Value<std_in_place_t> =
        Rc::new(RefCell::new(<std_in_place_t>::default()));
);
thread_local!(
    pub static in_place_index_1: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn __cpp2rust_construct_2(object: LvalueRef<N>, args: RvalueRef<N>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_3((object).clone(), RvalueRef::bind((args).clone()))
    };
}
pub fn __cpp2rust_construct_4(object: LvalueRef<Vec<i8>>, args: RvalueRef<Vec<i8>>) {
    let object = object.as_pointer();
    let args = args.as_pointer();
    {
        construct_at_5((object).clone(), RvalueRef::bind((args).clone()))
    };
}
impl std_unexpected_const_char_ptr_ {
    pub fn constructor_3_1(this: Ptr<Self>, error: Ptr<i8>) {
        field!(this, error_).write((error).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_unexpected_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    error_: Ptr<i8>,
}
impl std_unexpected_const_char_ptr_ {
    pub fn error_11(this: RvalueRef<Self>) -> RvalueRef<Ptr<i8>> {
        let this = this.as_pointer();
        return RvalueRef::bind(field_ptr!(this, error_));
    }
}
impl std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_9_1(this: Ptr<Self>, other: RvalueRef<std_unexpected_const_char_ptr_>) {
        let other = other.as_pointer();
        std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_4_1(field_ptr!(this, __base), unexpect_6 .with(|rc| *rc.borrow()) , RvalueRef::bind((  { std_unexpected_const_char_ptr_::error_11 ( RvalueRef::bind((other ).clone()) , ) }   ).as_pointer() )) ;
    }
}
impl std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_10_2(this: Ptr<Self>, mut _a0: std_in_place_t, args: Ptr<i8>) {
        std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2_2(field_ptr!(this, __base), in_place_0 .with(|rc| *rc.borrow()) , (args ).clone() ) ;
    }
}
thread_local!(
    static trivial__9: Value<bool> = Rc::new(RefCell::new((false) && (false)));
);
thread_local!(
    static copies__12: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static moves__15: Value<bool> = Rc::new(RefCell::new((true) && (true)));
);
thread_local!(
    static copy_assigns__18: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
thread_local!(
    static move_assigns__23: Value<bool> = Rc::new(RefCell::new(
        (true) && (true) && (true) && ((true) || (true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(40)] pub __base : std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) && ({
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((other ).clone()) , )
        }) {
            swap(
                ((anon_7::value_(field_ptr!(field_ptr!(this, __base), anon_7))).clone())
                    .bind_lvalue(),
                ((anon_7::value_(field_ptr!(field_ptr!(other, __base), anon_7))).clone())
                    .bind_lvalue(),
            );
        } else if (!({
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        })) && (!({
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((other ).clone()) , )
        })) {
            swap(
                ((anon_7::error_(field_ptr!(field_ptr!(this, __base), anon_7))).clone())
                    .bind_lvalue(),
                ((anon_7::error_(field_ptr!(field_ptr!(other, __base), anon_7))).clone())
                    .bind_lvalue(),
            );
        } else if !({
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) {
            {
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap ( LvalueRef::bind((other ).clone()) , LvalueRef ::bind ( (this ).clone() ) , )
            };
        } else {
            let error: Value<Vec<i8>> = Rc::new(RefCell::new(
                anon_7::error_(field_ptr!(field_ptr!(other, __base), anon_7))
                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            ));
            let _dtor_error = DestroyGuard::new(&error);
            {
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind((other ).clone()) , )
            };
            match ::libcc2rs::catch::<()>(&["..."], || {
                {
                    std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_N ( LvalueRef::bind((other ).clone()) , RvalueRef ::bind ( (anon_7::value_(field_ptr!(field_ptr!(this , __base) , anon_7) ) ).clone() ) , )
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    {
                        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind((other ).clone()) , RvalueRef ::bind ( error .as_pointer() ) , )
                    };
                    ::libcc2rs::rethrow();
                }
                _ => unreachable!(),
            };
            {
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
            };
            {
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( error .as_pointer() ) , )
            };
        }
    }
    pub fn operator_arrow_26(this: LvalueRef<Self>) -> Ptr<N> {
        let this = this.as_pointer();
        return (anon_7::value_(field_ptr!(field_ptr!(this, __base), anon_7))).clone();
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (field!(field!(this, __base), state_).read() as i32)
            == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32);
    }
    fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut state: std_cpp2rust_expected_state = field!(field!(this, __base), state_).read();
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_none);
        if (state as i32) == (std_cpp2rust_expected_state_cpp2rust_expected_value as i32) {
            {
                <N as Destructible>::destroy(LvalueRef::bind(
                    (anon_7::value_(field_ptr!(field_ptr!(this, __base), anon_7))).clone(),
                ))
            };
        } else {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                (anon_7::error_(field_ptr!(field_ptr!(this, __base), anon_7))).clone(),
            ));
        }
    }
    pub fn operator_assign_19_struct_N(
        this: LvalueRef<Self>,
        value: RvalueRef<N>,
    ) -> LvalueRef<
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_64_struct_N ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
        };
        return LvalueRef::bind((this).clone());
    }
    fn construct_value_61_struct_N(this: LvalueRef<Self>, args: RvalueRef<N>) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_2(
                LvalueRef::bind(
                    (anon_7::value_(field_ptr!(field_ptr!(this, __base), anon_7))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_value);
    }
    fn construct_error_62_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<i8>>,
    ) {
        let this = this.as_pointer();
        let args = args.as_pointer();
        {
            __cpp2rust_construct_4(
                LvalueRef::bind(
                    (anon_7::error_(field_ptr!(field_ptr!(this, __base), anon_7))).clone(),
                ),
                RvalueRef::bind((args).clone()),
            )
        };
        field!(field!(this, __base), state_)
            .write(std_cpp2rust_expected_state_cpp2rust_expected_error);
    }
    fn assign_value_64_struct_N(this: LvalueRef<Self>, value: RvalueRef<N>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if {
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        } {
            assign!(
                *anon_7::value_(field_ptr!(field_ptr!(this, __base), anon_7)) = RvalueRef(value)
            );
        } else {
            {
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
            };
            {
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_N ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , )
            };
        }
    }
    fn assign_value_64_const_struct_N_ref(this: LvalueRef<Self>, value: LvalueRef<Const<N>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        if {
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        } {
            assign!(*anon_7::value_(field_ptr!(field_ptr!(this, __base), anon_7)) = value);
        } else {
            {
                object!(object, N::constructor_2(LvalueRef::bind((value).clone())));
                {
                    std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
                };
                {
                    std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_value_61_struct_N ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( object .as_pointer() ) , )
                };
            }
        }
    }
    fn assign_error_65_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        error: LvalueRef<Const<Vec<i8>>>,
    ) {
        let this = this.as_pointer();
        let error = error.const_cast();
        if !({
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind(this.clone()) , )
        }) {
            {
                anon_7::error_(field_ptr!(field_ptr!(this, __base), anon_7))
                    .write({ (*error.upgrade().deref()).clone() });
            };
        } else {
            {
                let object: Value<Vec<i8>> =
                    Rc::new(RefCell::new((*error.upgrade().deref()).clone()));
                let _dtor_object = DestroyGuard::new(&object);
                {
                    std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::clear ( LvalueRef::bind(this.clone()) , )
                };
                {
                    std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::construct_error_62_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( object .as_pointer() ) , )
                };
            }
        }
    }
}
impl CopyAssignable
    for std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            >,
        >,
    ) -> LvalueRef<
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this == (other) {
            return LvalueRef::bind((this).clone());
        }
        if {
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::has_value ( LvalueRef::bind((other ).clone()) , )
        } {
            {
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_value_64_const_struct_N_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_7::value_(field_ptr!(field_ptr!(other , __base) , anon_7) ) ).clone() ) , )
            };
        } else {
            {
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::assign_error_65_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (anon_7::error_(field_ptr!(field_ptr!(other , __base) , anon_7) ) ).clone() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_unexpect_t {}
thread_local!(
    pub static unexpect_6: Value<std_unexpect_t> =
        Rc::new(RefCell::new(<std_unexpect_t>::default()));
);
impl std_unexpected_const_char_ptr_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_expected_unusable_true_ {}
impl std_cpp2rust_expected_unusable_true_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_value_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_cpp2rust_invoke_error_t {}
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_10: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
thread_local!(
    pub static cpp2rust_is_trivial_in_expected_11: Value<bool> = Rc::new(RefCell::new(
        (false) && (false) && (false) && (false) && (false),
    ));
);
pub type std_cpp2rust_expected_state = u8;
pub const std_cpp2rust_expected_state_cpp2rust_expected_error: std_cpp2rust_expected_state = 0;
pub const std_cpp2rust_expected_state_cpp2rust_expected_value: std_cpp2rust_expected_state = 1;
pub const std_cpp2rust_expected_state_cpp2rust_expected_none: std_cpp2rust_expected_state = 2;
impl std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2_2(this: Ptr<Self>, mut _a0: std_in_place_t , args: Ptr< i8 > , ) { field!(this, anon_7).write(<anon_7 as ZeroInitialization>::zero_init()); { temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));N::constructor_1(anon_7::value_( field_ptr!(this, anon_7) ), ParameterObject::bind(temporary!(__tmp_0 = Rc::new(RefCell::new({let mut __bytes = (args ).to_c_bytes(); __bytes.push(0); __bytes} )))) ) } ;
field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_value ); } }
impl std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_4_1(this: Ptr<Self>, mut _a0: std_unexpect_t , args: RvalueRef<Ptr< i8 > >, ) { let args = args.as_pointer(); field!(this, anon_7).write({ let __u: Value<anon_7> = Rc::new(RefCell::new(<anon_7 as ZeroInitialization>::zero_init())); anon_7::error_(__u.as_pointer()).write( {let mut __bytes = ( args.read()  ).to_c_bytes(); __bytes.push(0); __bytes} ); Rc::try_unwrap(__u).ok().unwrap().into_inner() } ); field!(this, state_).write(std_cpp2rust_expected_state_cpp2rust_expected_error ); } }
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(32)]
pub struct anon_7 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub value_: N,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub error_: Vec<i8>,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl anon_7 {
    pub fn none_(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn value_(this: Ptr<Self>) -> Ptr<N> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, value_)
    }
    pub fn error_(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, error_)
    }
}
impl Default for anon_7 {
    fn default() -> Self {
        <anon_7 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(32)]
    pub anon_7: anon_7,
    #[offset(32)]
    pub state_: std_cpp2rust_expected_state,
}
impl std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl Destructible for std_cpp2rust_expected_storage_N__std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_value as i32 )   {   { <N as Destructible>::destroy ( LvalueRef::bind((anon_7::value_(field_ptr!(this , anon_7) ) ).clone()) , ) }   ;
} else if   ( field!(this , state_).read() as i32 ) == ( std_cpp2rust_expected_state_cpp2rust_expected_error as i32 )   { Destructible::destroy(ReferenceBinding::bind_lvalue((anon_7::error_(field_ptr!(this , anon_7) ) ).clone())) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_7)));
} }
impl std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
pub fn swap_36(
    a: LvalueRef<
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    b: LvalueRef<
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::swap(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    };
}
thread_local!(
    pub static disable_sized_range_37: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct N {
    #[offset(0)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl N {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        field!(this, n).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<N>>) {
        let o = o.const_cast();
        field!(this, n).write(((*o.upgrade().deref()).n).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<N>) {
        let o = o.as_pointer();
        field!(this, n).write(field!(o, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl Destructible for N {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"-%s\n", field_ref!(this, n).decay());
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
    }
}
pub fn make_38(
    __return: Ptr<
        std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    mut i: i32,
) {
    if i < 0 {
        {
            temporary!(__tmp_1: Value<std_unexpected_const_char_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_9_1(__return.clone(), RvalueRef::bind(temporary!(__tmp_1, std_unexpected_const_char_ptr_::constructor_3_1(__tmp_1.as_pointer(), Ptr::<i8 >::from_string_literal(b"neg" ) ) ) ))
        };
        return;
    }
    std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_10_2(__return.clone(), in_place_0 .with(|rc| *rc.borrow()) , Ptr::<i8 >::from_string_literal(b"n1" ) ) ;
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"A")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        object!(
            a,
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |a| ({ make_38(a.clone(), 1,) })
        );
        {
            temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_2,
                    N::constructor_1(
                        __tmp_2.as_pointer(),
                        ParameterObject::bind(temporary!(
                            __tmp_3 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"fresh")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        ))
                    )
                );
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_struct_N ( LvalueRef::bind(a .as_pointer() ) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , )
            }
        };
        printf!( b"%s\n" ,  field_ref!(  { std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(a .as_pointer() ) , ) }   , n).decay()   );
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"B")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        object!(
            a,
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |a| ({ make_38(a.clone(), -1_i32,) })
        );
        object!(
            b,
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |b| ({ make_38(b.clone(), 1,) })
        );
        assign!(a = b);
        {
            temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_4: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_4,
                    N::constructor_1(
                        __tmp_4.as_pointer(),
                        ParameterObject::bind(temporary!(
                            __tmp_5 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"fresh")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        ))
                    )
                );
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_struct_N ( LvalueRef::bind(a .as_pointer() ) , RvalueRef ::bind ( __tmp_4.as_pointer() ) , )
            }
        };
        printf!( b"%s\n" ,  field_ref!(  { std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(a .as_pointer() ) , ) }   , n).decay()   );
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"C")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        object!(
            a,
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |a| ({ make_38(a.clone(), 1,) })
        );
        object!(
            b,
            std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___,
            |b| ({ make_38(b.clone(), -1_i32,) })
        );
        {
            swap_36(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        };
        printf!( b"%s\n" ,  field_ref!(  { std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(b .as_pointer() ) , ) }   , n).decay()   );
        {
            temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_6,
                    N::constructor_1(
                        __tmp_6.as_pointer(),
                        ParameterObject::bind(temporary!(
                            __tmp_7 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"fresh")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        ))
                    )
                );
                std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_19_struct_N ( LvalueRef::bind(b .as_pointer() ) , RvalueRef ::bind ( __tmp_6.as_pointer() ) , )
            }
        };
        printf!( b"%s\n" ,  field_ref!(  { std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_arrow_26 ( LvalueRef::bind(b .as_pointer() ) , ) }   , n).decay()   );
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"D")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        let s: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_s = DestroyGuard::new(&s);
        object!(n, N, |n| {
            temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            N::constructor_1(
                n.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_8 = Rc::new(RefCell::new((*s.borrow()).clone()))
                )),
            )
        });
        {
            temporary!(__tmp_10: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_9,
                    N::constructor_1(
                        __tmp_9.as_pointer(),
                        ParameterObject::bind(temporary!(
                            __tmp_10 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"fresh")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        ))
                    )
                );
                assign!(n = RvalueRef(__tmp_9))
            }
        };
        printf!(b"%s\n", field_ref!(n.as_pointer(), n).decay());
    }
    0
}
pub fn raw_address_39(object: LvalueRef<N>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_40(object: LvalueRef<Vec<i8>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_3(mut location: Ptr<N>, args: RvalueRef<N>) -> Ptr<N> {
    let args = args.as_pointer();
    {
        return {
            let __p =
                ({ raw_address_39(LvalueRef::bind((location).clone())) }).reinterpret_cast::<N>();
            N::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_5(mut location: Ptr<Vec<i8>>, args: RvalueRef<Vec<i8>>) -> Ptr<Vec<i8>> {
    let args = args.as_pointer();
    {
        return {
            let __p = ({ raw_address_40(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
impl Constructor<(RvalueRef<Self>,)> for N {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        N::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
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
impl MoveAssignable
    for std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_expected_N__std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_0.with(|_| ());
    let _ = in_place_index_1.with(|_| ());
    let _ = trivial__9.with(|_| ());
    let _ = copies__12.with(|_| ());
    let _ = moves__15.with(|_| ());
    let _ = copy_assigns__18.with(|_| ());
    let _ = move_assigns__23.with(|_| ());
    let _ = unexpect_6.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_10.with(|_| ());
    let _ = cpp2rust_is_trivial_in_expected_11.with(|_| ());
    let _ = disable_sized_range_37.with(|_| ());
}
