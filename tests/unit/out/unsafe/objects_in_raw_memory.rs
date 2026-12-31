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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    d_: *mut Vec<libc::c_char>,
    n_: usize,
    c_: usize,
}
impl Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn grow(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        let mut c: usize = if ((*this).c_ != 0) {
            ((*this).c_).wrapping_mul(2_usize)
        } else {
            2_usize
        };
        let mut d: *mut Vec<libc::c_char> = ((c_malloc(
            ((c as u64).wrapping_mul((::std::mem::size_of::<Vec<libc::c_char>>() as u64)) as usize),
        )) as *mut Vec<libc::c_char>);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).n_)) {
                'for_body: {
                    {
                        let __p: *mut Vec<libc::c_char> =
                            (d.offset((i) as isize) as *mut ::libc::c_void).cast();
                        (__p).write(std::mem::replace(
                            (&mut (*(*this).d_.offset((i) as isize))),
                            vec![0],
                        ));
                        __p
                    };
                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                        (*this).d_.offset((i) as isize),
                    ));
                }
                i.prefix_inc();
            }
        }
        c_free(((*this).d_ as *mut ::libc::c_void));
        (*this).d_ = d;
        (*this).c_ = c;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (*this).d_.offset((*(*this).n_.prefix_dec()) as isize),
        ));
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr()
            as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        return LvalueRef::bind(&mut (*(*this).d_.offset((i) as isize)));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        return (*this).n_;
    }
    pub unsafe fn begin(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = (this.as_ptr()
            as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        return (*this).d_;
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = (this.as_ptr()
            as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        return (*this).d_.offset(((*this).n_) as isize);
    }
    pub unsafe fn emplace_4_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr()
            as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        let a = (a.as_ptr() as *mut Vec<libc::c_char>);
        if (((*this).n_) == ((*this).c_)) {
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::grow(
                LvalueRef::bind(this),
            );
        }
        let mut p: *mut Vec<libc::c_char> = {
            let __p: *mut Vec<libc::c_char> =
                ((*this).d_.offset(((*this).n_) as isize) as *mut ::libc::c_void).cast();
            (__p).write((*a).clone());
            __p
        };
        (*this).n_.prefix_inc();
        return LvalueRef::bind(&mut (*p));
    }
    pub unsafe fn emplace_4_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        a: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr()
            as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        let a = (a.as_ptr() as *mut Vec<libc::c_char>);
        if (((*this).n_) == ((*this).c_)) {
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::grow(
                LvalueRef::bind(this),
            );
        }
        let mut p: *mut Vec<libc::c_char> = {
            let __p: *mut Vec<libc::c_char> =
                ((*this).d_.offset(((*this).n_) as isize) as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace((&mut (*a)), vec![0]));
            __p
        };
        (*this).n_.prefix_inc();
        return LvalueRef::bind(&mut (*p));
    }
    pub unsafe fn emplace_4_const_char__ref_arr3arr(
        this: LvalueRef<Self>,
        a: *const [libc::c_char; 3],
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr()
            as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        if (((*this).n_) == ((*this).c_)) {
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::grow(
                LvalueRef::bind(this),
            );
        }
        let mut p: *mut Vec<libc::c_char> = {
            let __p: *mut Vec<libc::c_char> =
                ((*this).d_.offset(((*this).n_) as isize) as *mut ::libc::c_void).cast();
            (__p).write({
                let mut __tmp_0 = { (*a).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_0),
                    (0..).take_while(|&i| *(__tmp_0).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            __p
        };
        (*this).n_.prefix_inc();
        return LvalueRef::bind(&mut (*p));
    }
}
impl Destructible for Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___);
        {
            let mut i: usize = (*this).n_;
            'loop_: while ((i.postfix_dec()) > (0_usize)) {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    (*this).d_.offset((i) as isize),
                ));
            }
        }
        c_free(((*this).d_ as *mut ::libc::c_void));
    }
}
impl Default for Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn default() -> Self {
        unsafe {
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
                d_: std::ptr::null_mut(),
                n_: 0_usize,
                c_: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Vec_Rec_ {
    d_: *mut Rec,
    n_: usize,
    c_: usize,
}
impl Vec_Rec_ {
    unsafe fn grow(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Vec_Rec_);
        let mut c: usize = if ((*this).c_ != 0) {
            ((*this).c_).wrapping_mul(2_usize)
        } else {
            2_usize
        };
        let mut d: *mut Rec =
            ((c_malloc(((c as u64).wrapping_mul((::std::mem::size_of::<Rec>() as u64)) as usize)))
                as *mut Rec);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).n_)) {
                'for_body: {
                    {
                        let __p: *mut Rec = (d.offset((i) as isize) as *mut ::libc::c_void).cast();
                        Rec::constructor_2(
                            __p,
                            RvalueRef::bind(&mut (*(*this).d_.offset((i) as isize))),
                        );
                        __p
                    };
                    <Rec as Destructible>::destroy(LvalueRef::bind(
                        &raw mut (*(*this).d_.offset((i) as isize)),
                    ));
                }
                i.prefix_inc();
            }
        }
        c_free(((*this).d_ as *mut ::libc::c_void));
        (*this).d_ = d;
        (*this).c_ = c;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_index(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Rec> {
        let this = (this.as_ptr() as *mut Vec_Rec_);
        return LvalueRef::bind(&mut (*(*this).d_.offset((i) as isize)));
    }
    pub unsafe fn begin(this: LvalueRef<Self>) -> *mut Rec {
        let this = (this.as_ptr() as *mut Vec_Rec_);
        return (*this).d_;
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> *mut Rec {
        let this = (this.as_ptr() as *mut Vec_Rec_);
        return (*this).d_.offset(((*this).n_) as isize);
    }
    pub unsafe fn emplace_4_int_const_char__ref_arr4arr(
        this: LvalueRef<Self>,
        a_0: RvalueRef<i32>,
        a_1: *const [libc::c_char; 4],
    ) -> LvalueRef<Rec> {
        let this = (this.as_ptr() as *mut Vec_Rec_);
        let a_0 = (a_0.as_ptr() as *mut i32);
        if (((*this).n_) == ((*this).c_)) {
            Vec_Rec_::grow(LvalueRef::bind(this));
        }
        let mut p: *mut Rec = {
            let __p: *mut Rec =
                ((*this).d_.offset(((*this).n_) as isize) as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
                Rec::constructor_1(
                    __p,
                    (*a_0),
                    ParameterObject::bind(temporary!(
                        __tmp_1 = {
                            let mut __tmp_2 = { (*a_1).as_ptr() };
                            std::slice::from_raw_parts(
                                (__tmp_2),
                                (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                )
            };
            __p
        };
        (*this).n_.prefix_inc();
        return LvalueRef::bind(&mut (*p));
    }
    pub unsafe fn emplace_4_int_const_char__ref_arr6arr(
        this: LvalueRef<Self>,
        a_0: RvalueRef<i32>,
        a_1: *const [libc::c_char; 6],
    ) -> LvalueRef<Rec> {
        let this = (this.as_ptr() as *mut Vec_Rec_);
        let a_0 = (a_0.as_ptr() as *mut i32);
        if (((*this).n_) == ((*this).c_)) {
            Vec_Rec_::grow(LvalueRef::bind(this));
        }
        let mut p: *mut Rec = {
            let __p: *mut Rec =
                ((*this).d_.offset(((*this).n_) as isize) as *mut ::libc::c_void).cast();
            {
                temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
                Rec::constructor_1(
                    __p,
                    (*a_0),
                    ParameterObject::bind(temporary!(
                        __tmp_3 = {
                            let mut __tmp_4 = { (*a_1).as_ptr() };
                            std::slice::from_raw_parts(
                                (__tmp_4),
                                (0..).take_while(|&i| *(__tmp_4).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                )
            };
            __p
        };
        (*this).n_.prefix_inc();
        return LvalueRef::bind(&mut (*p));
    }
}
impl Destructible for Vec_Rec_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Vec_Rec_);
        {
            let mut i: usize = (*this).n_;
            'loop_: while ((i.postfix_dec()) > (0_usize)) {
                <Rec as Destructible>::destroy(LvalueRef::bind(
                    &raw mut (*(*this).d_.offset((i) as isize)),
                ));
            }
        }
        c_free(((*this).d_ as *mut ::libc::c_void));
    }
}
impl Default for Vec_Rec_ {
    fn default() -> Self {
        unsafe {
            Vec_Rec_ {
                d_: std::ptr::null_mut(),
                n_: 0_usize,
                c_: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct Rec {
    pub id: i32,
    pub name: Vec<libc::c_char>,
    pub tags: Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl Rec {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut i: i32,
        n: ParameterObject<Vec<libc::c_char>>,
    ) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).id).write(i);
        (&raw mut (*this).name).write(std::mem::replace((&mut (*n)), vec![0]));
        (&raw mut (*this).tags).write(
            <Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___>::default(),
        );
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<Rec>) {
        let o = (o.as_ptr() as *mut Rec);
        (&raw mut (*this).id).write((*o).id);
        (&raw mut (*this).name).write(std::mem::replace((&mut (*o).name), vec![0]));
        (&raw mut (*this).tags).write(
            <Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___>::default(),
        );
        {
            let mut __begin1: *mut Vec<libc::c_char> =
                Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin(
                    LvalueRef::bind(&raw mut (*o).tags),
                );
            let mut __end1: *mut Vec<libc::c_char> =
                Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::end(
                    LvalueRef::bind(&raw mut (*o).tags),
                );
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let t: *mut Vec<libc::c_char> = &mut (*__begin1);
                Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::emplace_4_class_std_basic_string_char__ref ( LvalueRef::bind(&raw mut ( * this ) . tags ) , LvalueRef ::bind ( t ) , ) ;
            }
        }
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const Rec);
        return LvalueRef::bind(&(*this).name);
    }
}
impl Destructible for Rec {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Rec);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put(('~' as libc::c_char));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).id));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*this).name)));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).tags));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut v: Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ =
        <Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___>::default();
    let _dtor_v = DestroyGuard::new(&raw mut v);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (5)) {
            'for_body: {
                {
                    temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_5 = vec![
                                (((('a' as libc::c_char) as i32) + (i)) as libc::c_char);
                                (((i) + (1)) as usize) as usize
                            ]
                            .iter()
                            .cloned()
                            .chain(std::iter::once(0))
                            .collect::<Vec<_>>()
                        );
                        Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::emplace_4_class_std_basic_string_char_ ( LvalueRef::bind(&raw mut v ) , RvalueRef ::bind ( & mut __tmp_5 ) , )
                    })
                };
            }
            i.prefix_inc();
        }
    }
    match (
        (((Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::operator_index(
            LvalueRef::bind(&raw mut v),
            1_usize,
        ))
        .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
    ) {
        (__tmp_6,) => {
            let __s = ::std::slice::from_raw_parts((c"!".as_ptr()), libc::strlen((c"!".as_ptr())))
                .to_vec();
            (*__tmp_6).append_chars(&__s);
        }
    };
    match (
        (((Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::operator_index(
            LvalueRef::bind(&raw mut v),
            0_usize,
        ))
        .as_ptr() as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
    ) {
        (__tmp_7,) => {
            let mut __s =
                ::std::slice::from_raw_parts((c"zero".as_ptr()), libc::strlen((c"zero".as_ptr())))
                    .to_vec();
            __s.push(0);
            (*__tmp_7) = __s;
        }
    };
    {
        let mut __begin1: *mut Vec<libc::c_char> =
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin(
                LvalueRef::bind(&raw mut v),
            );
        let mut __end1: *mut Vec<libc::c_char> =
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::end(
                LvalueRef::bind(&raw mut v),
            );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let s: *mut Vec<libc::c_char> = &mut (*__begin1);
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*s))));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::pop(LvalueRef::bind(
        &raw mut v,
    ));
    {
        match (({
            let mut __tmp_9 = {
                (Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::size(
                    LvalueRef::bind(&raw const v),
                ) as u64)
            };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_9));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_8,) => {
                (( * __tmp_8 ) ).put((( ( ((( * ((Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_index ( LvalueRef::bind(&raw mut v ) , 3_usize , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ).len() - 1) ) as u64 ) ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut r: Vec_Rec_ = <Vec_Rec_>::default();
    let _dtor_r = DestroyGuard::new(&raw mut r);
    {
        temporary!(__tmp_10: i32 = ZeroInitialization::zero_init());
        Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::emplace_4_const_char__ref_arr3arr ( LvalueRef::bind(&raw mut ( * ((( { temporary!(__tmp_10 = 1 ); Vec_Rec_::emplace_4_int_const_char__ref_arr4arr ( LvalueRef::bind(&raw mut r ) , RvalueRef ::bind ( & mut __tmp_10 ) , & std::mem::transmute(*b"one\0") , ) } ) ).as_ptr() as *mut Rec ) ) . tags ) , & std::mem::transmute(*b"t1\0") , )
    };
    {
        temporary!(__tmp_11: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_11 = 2);
            Vec_Rec_::emplace_4_int_const_char__ref_arr4arr(
                LvalueRef::bind(&raw mut r),
                RvalueRef::bind(&mut __tmp_11),
                &std::mem::transmute(*b"two\0"),
            )
        })
    };
    {
        temporary!(__tmp_12: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_12 = 3);
            Vec_Rec_::emplace_4_int_const_char__ref_arr6arr(
                LvalueRef::bind(&raw mut r),
                RvalueRef::bind(&mut __tmp_12),
                &std::mem::transmute(*b"three\0"),
            )
        })
    };
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    let mut n: *mut Vec<libc::c_char> =
        (&mut (*((Vec_Rec_::operator_index(LvalueRef::bind(&raw mut r), 1_usize)).as_ptr()
            as *mut Rec))
            .name as *mut Vec<libc::c_char>);
    {
        let __s =
            ::std::slice::from_raw_parts((c"2".as_ptr()), libc::strlen((c"2".as_ptr()))).to_vec();
        (*n).append_chars(&__s);
    };
    (*((Vec_Rec_::operator_index(LvalueRef::bind(&raw mut r), 2_usize)).as_ptr() as *mut Rec)).id =
        7;
    {
        match ((match ((match (({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                (&(*((Rec::get(LvalueRef::bind(
                    &raw const (*((Vec_Rec_::operator_index(LvalueRef::bind(&raw mut r), 1_usize))
                        .as_ptr() as *mut Rec)),
                )))
                .as_ptr() as *const Vec<libc::c_char>))),
            ));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_15,) => {
                (*__tmp_15).put(
                    ((*((Vec_Rec_::operator_index(LvalueRef::bind(&raw mut r), 2_usize)).as_ptr()
                        as *mut Rec))
                        .id),
                );
                &raw mut (*__tmp_15)
            }
        } as *mut Stream),)
        {
            (__tmp_14,) => {
                (( * __tmp_14 ) ).put_str(&string_bytes((&( * ((Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_index ( LvalueRef::bind(&raw mut ( * ((Vec_Rec_ :: operator_index ( LvalueRef::bind(&raw mut r ) , 0_usize , ) ).as_ptr() as *mut Rec ) ) . tags ) , 0_usize , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) )));
                &raw mut (*__tmp_14)
            }
        } as *mut Stream),)
        {
            (__tmp_13,) => {
                (*__tmp_13).put(
                    (((Vec_Rec_::end(LvalueRef::bind(&raw mut r)) as usize)
                        .wrapping_sub(Vec_Rec_::begin(LvalueRef::bind(&raw mut r)) as usize)
                        .cast_signed()
                        / ::std::mem::size_of::<Rec>().cast_signed()) as i64),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut q: *mut Rec = Vec_Rec_::begin(LvalueRef::bind(&raw mut r));
    q.prefix_inc();
    {
        {
            match (({
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*q).name)));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_16,) => {
                    (*__tmp_16).put(
                        ((&mut (*((Vec_Rec_::operator_index(LvalueRef::bind(&raw mut r), 1_usize))
                            .as_ptr() as *mut Rec)) as *mut Rec)
                            == (q)),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(((n) == (&mut (*q).name as *mut Vec<libc::c_char>)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut buf: [u8; 64] = [0_u8; 64];
    let mut s: *mut Vec<libc::c_char> = {
        let __p: *mut Vec<libc::c_char> = (buf.as_mut_ptr() as *mut ::libc::c_void).cast();
        (__p).write(
            std::slice::from_raw_parts(
                (c"first".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"first".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        __p
    };
    let mut t: *mut Vec<libc::c_char> = {
        let __p: *mut Vec<libc::c_char> = (buf
            .as_mut_ptr()
            .offset((::std::mem::size_of::<Vec<libc::c_char>>()) as isize)
            as *mut ::libc::c_void)
            .cast();
        (__p).write(
            std::slice::from_raw_parts(
                (c"second".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"second".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec(),
        );
        __p
    };
    {
        {
            {
                match (({
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*s))));
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream),)
                {
                    (__tmp_17,) => {
                        (*__tmp_17).put_str(&string_bytes(
                            (&(*(buf
                                .as_mut_ptr()
                                .offset((::std::mem::size_of::<Vec<libc::c_char>>()) as isize)
                                as *mut Vec<libc::c_char>))),
                        ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(
                        (((t as usize).wrapping_sub(s as usize).cast_signed()
                            / ::std::mem::size_of::<Vec<libc::c_char>>().cast_signed())
                            as i64),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe())
                    .put(((s as *mut ::libc::c_void) == (buf.as_mut_ptr() as *mut ::libc::c_void)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    Destructible::destroy(ReferenceBinding::bind_lvalue(s));
    Destructible::destroy(ReferenceBinding::bind_lvalue(t));
    let mut m: *mut ::libc::c_void = c_malloc((::std::mem::size_of::<Rec>()));
    let mut x: *mut Rec = {
        let __p: *mut Rec = (m).cast();
        {
            temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Rec::constructor_1(
                __p,
                9,
                ParameterObject::bind(temporary!(
                    __tmp_18 = std::slice::from_raw_parts(
                        (c"nine".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"nine".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            )
        };
        __p
    };
    {
        let __s =
            ::std::slice::from_raw_parts((c"9".as_ptr()), libc::strlen((c"9".as_ptr()))).to_vec();
        ((*x).name).append_chars(&__s);
    };
    {
        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
            (&(*((Rec::get(LvalueRef::bind(&raw const (*(x).cast_const())))).as_ptr()
                as *const Vec<libc::c_char>))),
        ));
    };
    <Rec as Destructible>::destroy(LvalueRef::bind(&raw mut (*x)));
    c_free((m));
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
