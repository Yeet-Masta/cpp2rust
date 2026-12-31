#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Vec_Noisy__std_allocator_Noisy__ {
    pub a: CxxAllocator<Noisy>,
    pub d: *mut Noisy,
    pub n: usize,
    pub c: usize,
}
impl Vec_Noisy__std_allocator_Noisy__ {
    pub unsafe fn push(this: LvalueRef<Self>, v: LvalueRef<Const<Noisy>>) {
        let this = (this.as_ptr() as *mut Vec_Noisy__std_allocator_Noisy__);
        let v = (v.as_ptr() as *const Noisy);
        if (((*this).n) == ((*this).c)) {
            let mut k: usize = if ((*this).c != 0) {
                (2_usize).wrapping_mul((*this).c)
            } else {
                1_usize
            };
            let mut q: *mut Noisy = allocator_traits_allocate_0(LvalueRef::bind(&mut (*this).a), k);
            {
                let mut i: usize = 0_usize;
                'loop_: while ((i) < ((*this).n)) {
                    'for_body: {
                        ({
                            let _allocator: *mut CxxAllocator<Noisy> = &mut (*this).a;
                            let _object: *mut Noisy = q.offset((i) as isize);
                            let _args: *mut Noisy = &mut (*(*this).d.offset((i) as isize));
                            allocator_traits_construct_1(
                                LvalueRef::bind(_allocator),
                                _object,
                                RvalueRef::bind(_args),
                            )
                        });
                        ({
                            let _allocator: *mut CxxAllocator<Noisy> = &mut (*this).a;
                            let _object: *mut Noisy = (*this).d.offset((i) as isize);
                            allocator_traits_destroy_2(LvalueRef::bind(_allocator), _object)
                        });
                    }
                    i.postfix_inc();
                }
            }
            if !((*this).d).is_null() {
                ({
                    let _allocator: *mut CxxAllocator<Noisy> = &mut (*this).a;
                    let _pointer: *mut Noisy = (*this).d;
                    let _size: usize = (*this).c;
                    allocator_traits_deallocate_3(LvalueRef::bind(_allocator), _pointer, _size)
                });
            }
            (*this).d = q;
            (*this).c = k;
        }
        ({
            let _allocator: *mut CxxAllocator<Noisy> = &mut (*this).a;
            let _object: *mut Noisy = (*this).d.offset(((*this).n) as isize);
            allocator_traits_construct_4(LvalueRef::bind(_allocator), _object, LvalueRef::bind(v))
        });
        (*this).n.prefix_inc();
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        _a0: LvalueRef<Const<Vec_Noisy__std_allocator_Noisy__>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const Vec_Noisy__std_allocator_Noisy__);
        (&raw mut (*this).a).write(Default::default());
        (&raw mut (*this).d).write((*_a0).d);
        (&raw mut (*this).n).write((*_a0).n);
        (&raw mut (*this).c).write((*_a0).c);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(CxxAllocator::zero_init());
        (&raw mut (*this).d).write(std::ptr::null_mut());
        (&raw mut (*this).n).write(0_usize);
        (&raw mut (*this).c).write(0_usize);
    }
}
impl Destructible for Vec_Noisy__std_allocator_Noisy__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Vec_Noisy__std_allocator_Noisy__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).n)) {
                'for_body: {
                    ({
                        let _allocator: *mut CxxAllocator<Noisy> = &mut (*this).a;
                        let _object: *mut Noisy = (*this).d.offset((i) as isize);
                        allocator_traits_destroy_2(LvalueRef::bind(_allocator), _object)
                    });
                }
                i.postfix_inc();
            }
        }
        if !((*this).d).is_null() {
            ({
                let _allocator: *mut CxxAllocator<Noisy> = &mut (*this).a;
                let _pointer: *mut Noisy = (*this).d;
                let _size: usize = (*this).c;
                allocator_traits_deallocate_3(LvalueRef::bind(_allocator), _pointer, _size)
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    pub a: CxxAllocator<Vec<libc::c_char>>,
    pub d: *mut Vec<libc::c_char>,
    pub n: usize,
    pub c: usize,
}
impl Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn push ( this: LvalueRef<Self> , v: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this = (this.as_ptr() as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); let v = (v.as_ptr() as *const Vec<libc::c_char> ); if ( ( ( * this ) . n ) == ( ( * this ) . c ) ) { let mut k : usize = if ( ( * this ) . c != 0 ) { ( 2_usize ) . wrapping_mul ( ( * this ) . c ) } else { 1_usize } ;
;
;
let mut q : *mut Vec<libc::c_char> = allocator_traits_allocate_5 ( LvalueRef ::bind ( & mut ( * this ) . a ) , k , ) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( ( * this ) . n ) ) { 'for_body: { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . a ; let _object: *mut Vec<libc::c_char>  = q . offset ( ( i ) as isize ) ; let _args: *mut Vec<libc::c_char>  = & mut ( * ( * this ) . d . offset ( ( i ) as isize ) ) ; allocator_traits_construct_6 ( LvalueRef ::bind ( _allocator ) , _object , RvalueRef ::bind ( _args ) , ) } ) ;
( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . a ; let _object: *mut Vec<libc::c_char>  = ( * this ) . d . offset ( ( i ) as isize ) ; allocator_traits_destroy_7 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} i .postfix_inc() ;
} } if ! ( ( * this ) . d ).is_null() { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . a ; let _pointer: *mut Vec<libc::c_char>  = ( * this ) . d ; let _size: usize  = ( * this ) . c ; allocator_traits_deallocate_8 ( LvalueRef ::bind ( _allocator ) , _pointer , _size , ) } ) ;
} ( * this ) . d = q ;
( * this ) . c = k ;
} ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . a ; let _object: *mut Vec<libc::c_char>  = ( * this ) . d . offset ( ( ( * this ) . n ) as isize ) ; allocator_traits_construct_9 ( LvalueRef ::bind ( _allocator ) , _object , LvalueRef ::bind ( v ) , ) } ) ;
( * this ) . n .prefix_inc() ;
} pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).a).write(CxxAllocator::zero_init() ); (&raw mut (*this).d).write(std::ptr::null_mut() ); (&raw mut (*this).n).write(0_usize ); (&raw mut (*this).c).write(0_usize ); } }
impl Destructible for Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ); { let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( ( * this ) . n ) ) { 'for_body: { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . a ; let _object: *mut Vec<libc::c_char>  = ( * this ) . d . offset ( ( i ) as isize ) ; allocator_traits_destroy_7 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} i .postfix_inc() ;
} } if ! ( ( * this ) . d ).is_null() { ( { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . a ; let _pointer: *mut Vec<libc::c_char>  = ( * this ) . d ; let _size: usize  = ( * this ) . c ; allocator_traits_deallocate_8 ( LvalueRef ::bind ( _allocator ) , _pointer , _size , ) } ) ;
} Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).a));
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Noisy {
    pub v: i32,
}
impl Noisy {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Noisy>>) {
        let o = (o.as_ptr() as *const Noisy);
        (&raw mut (*this).v).write((*o).v);
        libc::printf(c"copy%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Noisy>) {
        let o = (o.as_ptr() as *mut Noisy);
        (&raw mut (*this).v).write((*o).v);
        (*o).v = 0;
    }
}
impl Destructible for Noisy {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Noisy);
        libc::printf(c"~%d ".as_ptr() as *const libc::c_char, ((*this).v));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: *mut Vec<libc::c_char> = {
        temporary!(__tmp_0: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate(
            (temporary!(__tmp_0 = CxxAllocator::zero_init())).bind_lvalue(),
            (1_usize),
        )
    };
    {
        let __p: *mut Vec<libc::c_char> = (s as *mut ::libc::c_void).cast();
        (__p).write(
            std::slice::from_raw_parts(
                (c"abc".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        __p
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*(s).cast_const()).as_ptr()),
    );
    Destructible::destroy(ReferenceBinding::bind_lvalue(s));
    {
        temporary!(__tmp_1: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::deallocate(
            (temporary!(__tmp_1 = CxxAllocator::zero_init())).bind_lvalue(),
            (s),
            (1_usize),
        )
    };
    object!(v, Vec_Noisy__std_allocator_Noisy__::constructor_1());
    {
        let mut i: i32 = 1;
        'loop_: while ((i) < (4)) {
            'for_body: {
                {
                    temporary!(__tmp_2: Noisy = ZeroInitialization::zero_init());
                    ({
                        temporary!(__tmp_2, Noisy::constructor_1(&raw mut __tmp_2, i));
                        Vec_Noisy__std_allocator_Noisy__::push(
                            LvalueRef::bind(&raw mut v),
                            LvalueRef::bind(&mut __tmp_2),
                        )
                    })
                };
            }
            i.postfix_inc();
        }
    }
    libc::printf(c"\n%d\n".as_ptr() as *const libc::c_char, (v.c as i32));
    object!(w, Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_1());
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_3 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push ( LvalueRef::bind(&raw mut w ) , LvalueRef ::bind ( & mut __tmp_3 ) , )
        })
    };
    {
        temporary!(__tmp_4: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_4 = std::slice::from_raw_parts(
                    (c"y".as_ptr()),
                    (0..).take_while(|&i| *(c"y".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push ( LvalueRef::bind(&raw mut w ) , LvalueRef ::bind ( & mut __tmp_4 ) , )
        })
    };
    {
        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_5 = std::slice::from_raw_parts(
                    (c"z".as_ptr()),
                    (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push ( LvalueRef::bind(&raw mut w ) , LvalueRef ::bind ( & mut __tmp_5 ) , )
        })
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*w.d.offset((2) as isize)).as_ptr()),
    );
    0
}
pub unsafe fn allocator_traits_allocate_0(
    allocator: LvalueRef<CxxAllocator<Noisy>>,
    mut size: usize,
) -> *mut Noisy {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Noisy>);
    return <CxxAllocator<Noisy> as Cpp17Allocator>::allocate((allocator).bind_lvalue(), (size));
}
pub unsafe fn allocator_traits_allocate_5(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut size: usize,
) -> *mut Vec<libc::c_char> {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate(
        (allocator).bind_lvalue(),
        (size),
    );
}
pub unsafe fn allocator_traits_deallocate_3(
    allocator: LvalueRef<CxxAllocator<Noisy>>,
    mut pointer: *mut Noisy,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Noisy>);
    <CxxAllocator<Noisy> as Cpp17Allocator>::deallocate(
        (allocator).bind_lvalue(),
        (pointer),
        (size),
    );
}
pub unsafe fn allocator_traits_deallocate_8(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut pointer: *mut Vec<libc::c_char>,
    mut size: usize,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::deallocate(
        (allocator).bind_lvalue(),
        (pointer),
        (size),
    );
}
pub unsafe fn __allocator_construct_10(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Noisy>>,
    mut object: *mut Noisy,
    args: LvalueRef<Const<Noisy>>,
) {
    let _a1 = (_a1.as_ptr() as *mut CxxAllocator<Noisy>);
    let args = (args.as_ptr() as *const Noisy);
    {
        let __p: *mut Noisy = (object as *mut ::libc::c_void).cast();
        Noisy::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __allocator_construct_11(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Noisy>>,
    mut object: *mut Noisy,
    args: RvalueRef<Noisy>,
) {
    let _a1 = (_a1.as_ptr() as *mut CxxAllocator<Noisy>);
    let args = (args.as_ptr() as *mut Noisy);
    {
        let __p: *mut Noisy = (object as *mut ::libc::c_void).cast();
        Noisy::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn __allocator_construct_12(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a1 = (_a1.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn __allocator_construct_13(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a1 = (_a1.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace((&mut (*args)), vec![0]));
        __p
    };
}
pub unsafe fn allocator_traits_construct_4(
    allocator: LvalueRef<CxxAllocator<Noisy>>,
    mut object: *mut Noisy,
    args: LvalueRef<Const<Noisy>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Noisy>);
    let args = (args.as_ptr() as *const Noisy);
    __allocator_construct_10(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        LvalueRef::bind(args),
    );
}
pub unsafe fn allocator_traits_construct_1(
    allocator: LvalueRef<CxxAllocator<Noisy>>,
    mut object: *mut Noisy,
    args: RvalueRef<Noisy>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Noisy>);
    let args = (args.as_ptr() as *mut Noisy);
    __allocator_construct_11(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        RvalueRef::bind(args),
    );
}
pub unsafe fn allocator_traits_construct_9(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *const Vec<libc::c_char>);
    __allocator_construct_12(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        LvalueRef::bind(args),
    );
}
pub unsafe fn allocator_traits_construct_6(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    let args = (args.as_ptr() as *mut Vec<libc::c_char>);
    __allocator_construct_13(
        0_i64,
        LvalueRef::bind(allocator),
        object,
        RvalueRef::bind(args),
    );
}
pub unsafe fn __allocator_destroy_14(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Noisy>>,
    mut object: *mut Noisy,
) {
    let _a1 = (_a1.as_ptr() as *mut CxxAllocator<Noisy>);
    <Noisy as Destructible>::destroy(LvalueRef::bind(&raw mut (*object)));
}
pub unsafe fn __allocator_destroy_15(
    mut _a0: i64,
    _a1: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a1 = (_a1.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_traits_destroy_2(
    allocator: LvalueRef<CxxAllocator<Noisy>>,
    mut object: *mut Noisy,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Noisy>);
    __allocator_destroy_14(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn allocator_traits_destroy_7(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>);
    __allocator_destroy_15(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn __cpp2rust_init_globals() {}
