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
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct Vec_Noisy__std_allocator_Noisy__ {
    #[offset(0)]
    #[byte_size(1)]
    pub a: CxxAllocator<Noisy>,
    #[offset(8)]
    #[byte_size(8)]
    pub d: Ptr<Noisy>,
    #[offset(16)]
    pub n: usize,
    #[offset(24)]
    pub c: usize,
}
impl Vec_Noisy__std_allocator_Noisy__ {
    pub fn push(this: LvalueRef<Self>, v: LvalueRef<Const<Noisy>>) {
        let this = this.as_pointer();
        let v = v.const_cast();
        if (this.with(|__s| __s.n) == this.with(|__s| __s.c)) {
            let mut k: usize = if (this.with(|__s| __s.c) != 0) {
                (2_usize).wrapping_mul(this.with(|__s| __s.c))
            } else {
                1_usize
            };
            let mut q: Ptr<Noisy> =
                ({ allocator_traits_allocate_0(LvalueRef::bind(field_ptr!(this, a)), k) });
            {
                let mut i: usize = 0_usize;
                'loop_: while (i < this.with(|__s| __s.n)) {
                    'for_body: {
                        ({
                            allocator_traits_construct_1(
                                LvalueRef::bind(field_ptr!(this, a)),
                                q.offset((i) as isize),
                                RvalueRef::bind(
                                    this.with(|__s| __s.d.clone()).offset((i) as isize),
                                ),
                            )
                        });
                        ({
                            allocator_traits_destroy_2(
                                LvalueRef::bind(field_ptr!(this, a)),
                                this.with(|__s| __s.d.clone()).offset((i) as isize),
                            )
                        });
                    }
                    i.postfix_inc();
                }
            }
            if !(this.with(|__s| __s.d.clone())).is_null() {
                ({
                    allocator_traits_deallocate_3(
                        LvalueRef::bind(field_ptr!(this, a)),
                        this.with(|__s| __s.d.clone()),
                        this.with(|__s| __s.c),
                    )
                });
            }
            field!(this, d).write((q).clone());
            field!(this, c).write(k);
        }
        ({
            allocator_traits_construct_4(
                LvalueRef::bind(field_ptr!(this, a)),
                this.with(|__s| __s.d.clone())
                    .offset((this.with(|__s| __s.n)) as isize),
                LvalueRef::bind((v).clone()),
            )
        });
        field!(this, n).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Vec_Noisy__std_allocator_Noisy__>>) {
        let _a0 = _a0.const_cast();
        field!(this, a).write(Default::default());
        field!(this, d).write(_a0.with(|__s| __s.d.clone()));
        field!(this, n).write(_a0.with(|__s| __s.n));
        field!(this, c).write(_a0.with(|__s| __s.c));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(CxxAllocator::zero_init());
        field!(this, d).write(Ptr::<Noisy>::null());
        field!(this, n).write(0_usize);
        field!(this, c).write(0_usize);
    }
}
impl Destructible for Vec_Noisy__std_allocator_Noisy__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.n)) {
                'for_body: {
                    ({
                        allocator_traits_destroy_2(
                            LvalueRef::bind(field_ptr!(this, a)),
                            this.with(|__s| __s.d.clone()).offset((i) as isize),
                        )
                    });
                }
                i.postfix_inc();
            }
        }
        if !(this.with(|__s| __s.d.clone())).is_null() {
            ({
                allocator_traits_deallocate_3(
                    LvalueRef::bind(field_ptr!(this, a)),
                    this.with(|__s| __s.d.clone()),
                    this.with(|__s| __s.c),
                )
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(1)]
    pub a: CxxAllocator<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    pub d: Ptr<Vec<i8>>,
    #[offset(16)]
    pub n: usize,
    #[offset(24)]
    pub c: usize,
}
impl Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn push ( this: LvalueRef<Self> , v: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let v = v.const_cast(); if ( this .with(|__s| __s . n ) == this .with(|__s| __s . c ) ) { let mut k : usize = if ( this .with(|__s| __s . c ) != 0 ) { ( 2_usize ) . wrapping_mul ( this .with(|__s| __s . c ) ) } else { 1_usize } ;
;
;
let mut q : Ptr< Vec<i8> > = ( { allocator_traits_allocate_5 ( LvalueRef ::bind ( field_ptr!(this , a) ) , k , ) } ) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < this .with(|__s| __s . n ) ) { 'for_body: { ( { allocator_traits_construct_6 ( LvalueRef ::bind ( field_ptr!(this , a) ) , q . offset ( ( i ) as isize ) , RvalueRef ::bind ( this .with(|__s| __s . d .clone()) . offset ( ( i ) as isize ) ) , ) } ) ;
( { allocator_traits_destroy_7 ( LvalueRef ::bind ( field_ptr!(this , a) ) , this .with(|__s| __s . d .clone()) . offset ( ( i ) as isize ) , ) } ) ;
} i . postfix_inc () ;
} } if ! ( this .with(|__s| __s . d .clone()) ).is_null() { ( { allocator_traits_deallocate_8 ( LvalueRef ::bind ( field_ptr!(this , a) ) , this .with(|__s| __s . d .clone()) , this .with(|__s| __s . c ) , ) } ) ;
} field!(this , d) .write( (q ).clone() ) ;
field!(this , c) .write( k ) ;
} ( { allocator_traits_construct_9 ( LvalueRef ::bind ( field_ptr!(this , a) ) , this .with(|__s| __s . d .clone()) . offset ( ( this .with(|__s| __s . n ) ) as isize ) , LvalueRef ::bind ( (v ).clone() ) , ) } ) ;
field!(this , n) .with_mut(|__v| { __v. prefix_inc (); }) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, a).write(CxxAllocator::zero_init() ); field!(this, d).write(Ptr::<Vec<i8>>::null() ); field!(this, n).write(0_usize ); field!(this, c).write(0_usize ); } }
impl Destructible for Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < this .with(|__s| __s . n ) ) { 'for_body: { ( { allocator_traits_destroy_7 ( LvalueRef ::bind ( field_ptr!(this , a) ) , this .with(|__s| __s . d .clone()) . offset ( ( i ) as isize ) , ) } ) ;
} i . postfix_inc () ;
} } if ! ( this .with(|__s| __s . d .clone()) ).is_null() { ( { allocator_traits_deallocate_8 ( LvalueRef ::bind ( field_ptr!(this , a) ) , this .with(|__s| __s . d .clone()) , this .with(|__s| __s . c ) , ) } ) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, a)));
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(4)]
pub struct Noisy {
    #[offset(0)]
    pub v: i32,
}
impl Noisy {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Noisy>>) {
        let o = o.const_cast();
        field!(this, v).write(o.with(|__s| __s.v));
        printf!(b"copy%d ", this.with(|__s| __s.v));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Noisy>) {
        let o = o.as_pointer();
        field!(this, v).write(o.with(|__s| __s.v));
        field!(o, v).write(0);
    }
}
impl Destructible for Noisy {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~%d ", this.with(|__s| __s.v));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut s: Ptr<Vec<i8>> = {
        temporary!(__tmp_0: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(
            (temporary!(__tmp_0 = Rc::new(RefCell::new(CxxAllocator::zero_init())))).bind_lvalue(),
            (1_usize),
        )
    };
    {
        let __p = ((s).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        __p
    };
    printf!(b"%s\n", (s.decay()));
    Destructible::destroy(ReferenceBinding::bind_lvalue((s).clone()));
    {
        temporary!(__tmp_1: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        <CxxAllocator<Vec<i8>> as Cpp17Allocator>::deallocate(
            (temporary!(__tmp_1 = Rc::new(RefCell::new(CxxAllocator::zero_init())))).bind_lvalue(),
            ((s).clone()),
            (1_usize),
        )
    };
    object!(v, Vec_Noisy__std_allocator_Noisy__::constructor_1());
    {
        let mut i: i32 = 1;
        'loop_: while (i < 4) {
            'for_body: {
                {
                    temporary!(__tmp_2: Value<Noisy > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(__tmp_2, Noisy::constructor_1(__tmp_2.as_pointer(), i));
                        Vec_Noisy__std_allocator_Noisy__::push(
                            LvalueRef::bind(v.as_pointer()),
                            LvalueRef::bind(__tmp_2.as_pointer()),
                        )
                    })
                };
            }
            i.postfix_inc();
        }
    }
    printf!(b"\n%d\n", ({ (*v.borrow()).c } as i32));
    object!(w, Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1());
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push ( LvalueRef::bind(w .as_pointer() ) , LvalueRef ::bind ( __tmp_3.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push ( LvalueRef::bind(w .as_pointer() ) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , )
        })
    };
    {
        temporary!(__tmp_5: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push ( LvalueRef::bind(w .as_pointer() ) , LvalueRef ::bind ( __tmp_5.as_pointer() ) , )
        })
    };
    printf!(
        b"%s\n",
        ({ (*w.borrow()).d.clone() }.offset((2) as isize).decay())
    );
    0
}
pub fn allocator_traits_allocate_0(
    allocator: LvalueRef<CxxAllocator<Noisy>>,
    mut size: usize,
) -> Ptr<Noisy> {
    let allocator = allocator.as_pointer();
    return <CxxAllocator<Noisy> as Cpp17Allocator>::allocate(
        ((allocator).clone()).bind_lvalue(),
        (size),
    );
}
pub fn allocator_traits_allocate_5(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut size: usize,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(
        ((allocator).clone()).bind_lvalue(),
        (size),
    );
}
pub fn allocator_traits_deallocate_3(
    allocator: LvalueRef<CxxAllocator<Noisy>>,
    mut pointer: Ptr<Noisy>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    <CxxAllocator<Noisy> as Cpp17Allocator>::deallocate(
        ((allocator).clone()).bind_lvalue(),
        ((pointer).clone()),
        (size),
    );
}
pub fn allocator_traits_deallocate_8(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut pointer: Ptr<Vec<i8>>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    <CxxAllocator<Vec<i8>> as Cpp17Allocator>::deallocate(
        ((allocator).clone()).bind_lvalue(),
        ((pointer).clone()),
        (size),
    );
}
pub fn __allocator_construct_10(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Noisy>>,
    mut object: Ptr<Noisy>,
    args: LvalueRef<Const<Noisy>>,
) {
    let _a1 = _a1.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Noisy>();
        Noisy::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __allocator_construct_11(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Noisy>>,
    mut object: Ptr<Noisy>,
    args: RvalueRef<Noisy>,
) {
    let _a1 = _a1.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Noisy>();
        Noisy::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn __allocator_construct_12(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let _a1 = _a1.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn __allocator_construct_13(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a1 = _a1.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_traits_construct_4(
    allocator: LvalueRef<CxxAllocator<Noisy>>,
    mut object: Ptr<Noisy>,
    args: LvalueRef<Const<Noisy>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    ({
        __allocator_construct_10(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            LvalueRef::bind((args).clone()),
        )
    });
}
pub fn allocator_traits_construct_1(
    allocator: LvalueRef<CxxAllocator<Noisy>>,
    mut object: Ptr<Noisy>,
    args: RvalueRef<Noisy>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    ({
        __allocator_construct_11(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn allocator_traits_construct_9(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.const_cast();
    ({
        __allocator_construct_12(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            LvalueRef::bind((args).clone()),
        )
    });
}
pub fn allocator_traits_construct_6(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let allocator = allocator.as_pointer();
    let args = args.as_pointer();
    ({
        __allocator_construct_13(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn __allocator_destroy_14(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Noisy>>,
    mut object: Ptr<Noisy>,
) {
    let _a1 = _a1.as_pointer();
    ({ <Noisy as Destructible>::destroy(LvalueRef::bind((object).clone())) });
}
pub fn __allocator_destroy_15(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
) {
    let _a1 = _a1.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_traits_destroy_2(
    allocator: LvalueRef<CxxAllocator<Noisy>>,
    mut object: Ptr<Noisy>,
) {
    let allocator = allocator.as_pointer();
    ({
        __allocator_destroy_14(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    });
}
pub fn allocator_traits_destroy_7(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
) {
    let allocator = allocator.as_pointer();
    ({
        __allocator_destroy_15(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    });
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
