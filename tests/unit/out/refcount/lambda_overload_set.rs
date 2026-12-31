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
#[byte_size(4)]
pub struct Two__lambda_at_lambda_overload_set_cpp_19_12____lambda_at_lambda_overload_set_cpp_20_12__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: FnPtr<fn(i32) -> i32>,
    #[offset(0)]
    #[byte_size(4)]
    pub __base_1: FnPtr<fn(f64) -> f64>,
}
impl Two__lambda_at_lambda_overload_set_cpp_19_12____lambda_at_lambda_overload_set_cpp_20_12__ {
    pub fn constructor_1(this: Ptr<Self>, a: FnPtr<fn(i32) -> i32>, b: FnPtr<fn(f64) -> f64>) {
        let a: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(a));
        let b: Value<FnPtr<fn(f64) -> f64>> = Rc::new(RefCell::new(b));
        field!(this, __base).write((*a.borrow()).copy_from());
        field!(this, __base_1).write((*b.borrow()).copy_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(40)]
pub struct Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: FnPtr<fn(i32) -> i32>,
    #[offset(8)]
    #[byte_size(32)]
    pub __base_1: FnPtr<fn(Ptr<Vec<i8>>, LvalueRef<Const<Vec<i8>>>)>,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_2: Plain,
}
impl Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write((*_a0.upgrade().deref()) . __base .move_from() ); field!(this, __base_1).write((*_a0.upgrade().deref()) . __base_1 .move_from() ); field!(this, __base_2).write({ (*_a0.upgrade().deref()) . __base_2  } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Over__lambda_at_lambda_overload_set_cpp_32_10____lambda_at_lambda_overload_set_cpp_32_44__
{
    #[offset(0)]
    #[byte_size(1)]
    pub __base: FnPtr<Generic>,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: FnPtr<fn(Ptr<i8>) -> i8>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Over__lambda_at_lambda_overload_set_cpp_35_10____lambda_at_lambda_overload_set_cpp_35_44__
{
    #[offset(0)]
    #[byte_size(4)]
    pub __base: FnPtr<fn(i32) -> i32>,
    #[offset(0)]
    #[byte_size(1)]
    pub __base_1: FnPtr<fn(f64) -> i32>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct Over__lambda_at_lambda_overload_set_cpp_19_12__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: FnPtr<fn(i32) -> i32>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Plain {}
impl Plain {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut c: i8) -> i32 {
        let this = this.const_cast();
        return ((c as i32) + 1);
    }
}
pub fn call_0(
    f: LvalueRef<Const<Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ >>,
    mut x: i32,
) -> i32 {
    let f = f.const_cast();
    return ({ ({ ((*f.upgrade().deref()).__base).clone() }).call(x) });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let base: Value<i32> = Rc::new(RefCell::new(10));
    let pre: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"p:")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_pre = DestroyGuard::new(&pre);
    let a: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut i: i32| -> i32 {
            {
                return (i * 2);
            }
        },
    )));
    let b: Value<FnPtr<fn(f64) -> f64>> = Rc::new(RefCell::new(lambda!(
        {
            let base: Value<i32> = Rc::new(RefCell::new((*base.borrow())));
        },
        |mut d: f64| -> f64 {
            return (d + ((*base.borrow()) as f64));
        }
    )));
    object!(two, Two__lambda_at_lambda_overload_set_cpp_19_12____lambda_at_lambda_overload_set_cpp_20_12__::constructor_1({ (*a.borrow()) .copy_from()  }, { (*b.borrow()) .copy_from()  }));
    printf!(
        b"%d %g\n",
        { ({ (*two.borrow()).__base.call(4,) }) },
        ({ (*two.borrow()).__base_1.call(1.5_f64,) })
    );
    let o : Value<Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ > = Rc::new(RefCell::new(Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ { __base : lambda! ( { let base : Ptr< i32 > = base .as_pointer() ;
} , | mut i : i32 , | -> i32 { { base.with_mut(|__v| *__v = *__v + i ) } ;
return (base.read()) ;
} ) , __base_1 : lambda! ( { let pre : Value<Vec<i8> > = Rc::new(RefCell::new((((*pre.borrow()) ) ).clone())) ;
} , | __return: Ptr< Vec<i8> > , s: LvalueRef<Const<Vec<i8> >>, | { let s = s.const_cast(); __return .write ( {let mut __s = ({ ((*pre.borrow()) ).clone() }); __s.append_chars(((*s.upgrade().deref()) ).chars()); __s} ) ;
return ;
;
} ) , __base_2 : <Plain >::default() , } )) ;
    let _dtor_o = DestroyGuard::new(&o);
    {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %s %d\n",
            { ({ (*o.borrow()).__base.call(5,) }) },
            (temporary!(
                __tmp_0,
                ({
                    temporary!(
                        __tmp_1 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    (*o.borrow())
                        .__base_1
                        .call(__tmp_0.as_pointer(), LvalueRef::bind(__tmp_1.as_pointer()))
                })
            )
            .decay()),
            ({
                Plain::operator_call(
                    LvalueRef::bind(field_ptr!(o.as_pointer(), __base_2)),
                    ('a' as i8),
                )
            })
        )
    };
    printf!(
        b"%d %d\n",
        { (*base.borrow()) },
        ({ call_0(LvalueRef::bind(o.as_pointer()), 1,) })
    );
    let copy : Value<Over__lambda_at_lambda_overload_set_cpp_23_10____lambda_at_lambda_overload_set_cpp_27_10___Plain_ > = Rc::new(RefCell::new(((*o.borrow()) ).clone() )) ;
    let _dtor_copy = DestroyGuard::new(&copy);
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %s\n",
            { ({ (*copy.borrow()).__base.call(2,) }) },
            (temporary!(
                __tmp_2,
                ({
                    temporary!(
                        __tmp_3 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    (*copy.borrow())
                        .__base_1
                        .call(__tmp_2.as_pointer(), LvalueRef::bind(__tmp_3.as_pointer()))
                })
            )
            .decay())
        )
    };
    let g : Value<Over__lambda_at_lambda_overload_set_cpp_32_10____lambda_at_lambda_overload_set_cpp_32_44__ > = Rc::new(RefCell::new(Over__lambda_at_lambda_overload_set_cpp_32_10____lambda_at_lambda_overload_set_cpp_32_44__ { __base : lambda! ( Generic , { } , | mut x : f64 , | -> usize { return ::std::mem::size_of::<f64>() ;
} ) , __base_1 : FnPtr::<fn(Ptr< i8 > ,) -> i8 >::new ( | mut s : Ptr< i8 > , | -> i8 { { return ( elem!(s , 0 ) .read() ) ;
} } ) , } )) ;
    printf!(
        b"%d %c\n",
        {
            (({ (*g.borrow()).__base.spec::<fn(f64) -> usize>(0).call(1_f64) }) as i32)
        },
        (({
            (*g.borrow())
                .__base_1
                .call(Ptr::<i8>::from_string_literal(b"hey"))
        }) as i32)
    );
    let n: Value<i32> = Rc::new(RefCell::new(0));
    let m : Value<Over__lambda_at_lambda_overload_set_cpp_35_10____lambda_at_lambda_overload_set_cpp_35_44__ > = Rc::new(RefCell::new(Over__lambda_at_lambda_overload_set_cpp_35_10____lambda_at_lambda_overload_set_cpp_35_44__ { __base : lambda! ( { let n : Value<i32 > = Rc::new(RefCell::new((*n.borrow()) )) ;
} , | mut _a0 : i32 , | -> i32 { return (*(*n.borrow_mut()) .prefix_inc()) ;
} ) , __base_1 : FnPtr::<fn(f64 ,) -> i32 >::new ( | mut _a0 : f64 , | -> i32 { { return 0 ;
} } ) , } )) ;
    ({ (*m.borrow()).__base.call(1) });
    ({ (*m.borrow()).__base.call(1) });
    printf!(
        b"%d %d\n",
        ({ (*m.borrow()).__base.call(1,) }),
        (*n.borrow())
    );
    temporary!(__tmp_4: Value<Over__lambda_at_lambda_overload_set_cpp_19_12__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let ref_: Ptr<Over__lambda_at_lambda_overload_set_cpp_19_12__> = temporary!(
        __tmp_4 = Rc::new(RefCell::new(
            Over__lambda_at_lambda_overload_set_cpp_19_12__ {
                __base: (*a.borrow()).copy_from(),
            }
        ))
    );
    printf!(
        b"%d\n",
        ({ ({ ((*ref_.upgrade().deref()).__base).clone() }).call(21,) })
    );
    let as_base: Ptr<FnPtr<fn(i32) -> i32>> = field_ptr!(ref_, __base);
    printf!(
        b"%d\n",
        ({ ({ (*as_base.upgrade().deref()).clone() }).call(3,) })
    );
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
