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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub union Num {
    pub i: i32,
    pub f: f32,
    pub b: [u8; 4],
}
impl Num {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(Num { i: 7 });
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: f32) {
        this.write(Num { f: x });
    }
    pub unsafe fn construct_2(this: *mut Self, mut a: i32, mut b: i32) {
        this.write(Num { i: ((a) + (b)) });
    }
    pub unsafe fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Num);
        return (((*this).i) * (2));
    }
    pub unsafe fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = (this.as_ptr() as *mut Num);
        (*this).i = v;
    }
    pub unsafe fn make() -> Num {
        return {
            let mut __v: Num = ZeroInitialization::zero_init();
            Num::construct_2(&raw mut __v, 1, 2);
            __v
        };
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Self>, mut d: i32) -> LvalueRef<Num> {
        let this = (this.as_ptr() as *mut Num);
        (*this).i += d;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Num>>) -> bool {
        let this = (this.as_ptr() as *const Num);
        let o = (o.as_ptr() as *const Num);
        return (((*this).i) == ((*o).i));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct P {
    pub x: i32,
    pub n: Vec<libc::c_char>,
}
impl P {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut x: i32,
        n: ParameterObject<Vec<libc::c_char>>,
    ) {
        let n = (n.as_ptr() as *mut Vec<libc::c_char>);
        (&raw mut (*this).x).write(x);
        (&raw mut (*this).n).write((*n).clone());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"P".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
            {
                (*libcc2rs::cout_unsafe()).put((x));
            }
        };
    }
    pub unsafe fn len(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const P);
        return ((((*this).x as usize).wrapping_add((((*this).n).len() - 1))) as i32);
    }
}
impl Destructible for P {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut P);
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"~P".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
            {
                (*libcc2rs::cout_unsafe()).put(((*this).x));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).n));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union Cell {
    pub e: i32,
    pub p: ::std::mem::ManuallyDrop<P>,
    pub v: ::std::mem::ManuallyDrop<CxxVector<i32>>,
}
impl Cell {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(Cell { e: 0 });
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: i32, mut s: *const libc::c_char) {
        this.write(unsafe { std::mem::zeroed() });
        {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            P::constructor_1(
                (&raw const (*this).p).cast_mut().cast::<P>(),
                x,
                ParameterObject::bind(temporary!(
                    __tmp_0 = std::slice::from_raw_parts(
                        (s),
                        (0..).take_while(|&i| *(s).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
}
impl Destructible for Cell {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Cell);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
pub union anon_0 {
    pub val: ::std::mem::ManuallyDrop<P>,
    pub none: libc::c_char,
}
impl Default for anon_0 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Opt {
    pub has: bool,
    pub anon_0: anon_0,
}
impl Opt {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).has).write(false);
        (&raw mut (*this).anon_0).write(anon_0 {
            none: (0 as libc::c_char),
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, mut x: i32) {
        (&raw mut (*this).has).write(true);
        (&raw mut (*this).anon_0).write(unsafe { std::mem::zeroed() });
        {
            temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
            P::constructor_1(
                (&raw const (*(&raw mut (*this).anon_0)).val)
                    .cast_mut()
                    .cast::<P>(),
                x,
                ParameterObject::bind(temporary!(
                    __tmp_1 = std::slice::from_raw_parts(
                        (c"opt".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"opt".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Self>) -> *mut P {
        let this = (this.as_ptr() as *mut Opt);
        return (&mut (*(&raw const (*this).anon_0.val).cast_mut().cast::<P>()) as *mut P);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<P>> {
        let this = (this.as_ptr() as *const Opt);
        return LvalueRef::bind(&(*(&raw const (*this).anon_0.val).cast_mut().cast::<P>()));
    }
}
impl Destructible for Opt {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Opt);
        if (*this).has {
            <P as Destructible>::destroy(LvalueRef::bind(
                &raw mut (*(&raw const (*this).anon_0.val).cast_mut().cast::<P>()),
            ));
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).anon_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub union Arr {
    pub s: ::std::mem::ManuallyDrop<[Vec<libc::c_char>; 2]>,
    pub z: i32,
}
impl Arr {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(Arr { z: 1 });
    }
}
impl Destructible for Arr {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Arr);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, Num::constructor_1());
    object!(b, Num::construct_1(1.5_f32));
    object!(c, Num::construct_2(3, 4));
    {
        match ((match (({
            {
                {
                    (*libcc2rs::cout_unsafe()).put((a.i));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((b.f));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((c.i));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_3,) => {
                (*__tmp_3).put((Num::twice(LvalueRef::bind(&raw const c))));
                &raw mut (*__tmp_3)
            }
        } as *mut Stream),)
        {
            (__tmp_2,) => {
                (*__tmp_2)
                    .put((Num::operator_eq(LvalueRef::bind(&raw const a), LvalueRef::bind(&c))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    Num::set(LvalueRef::bind(&raw mut c), 5);
    Num::operator_add_assign(LvalueRef::bind(&raw mut c), 6);
    {
        {
            match (({
                (*libcc2rs::cout_unsafe()).put((c.i));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_4,) => {
                    (*__tmp_4).put((Num::make().i));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((b.b[(3) as usize] as i32));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut d: Num = c;
    Num::set(LvalueRef::bind(&raw mut d), 1);
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put((c.i));
            };
            {
                (*libcc2rs::cout_unsafe()).put((d.i));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        object!(x, Cell::constructor_1());
        x.e = 4;
        {
            (*libcc2rs::cout_unsafe()).put((x.e));
        };
        {
            let __p: *mut P = ((&mut (*(&raw const x.p).cast_mut().cast::<P>()) as *mut P)
                as *mut ::libc::c_void)
                .cast();
            {
                temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
                P::constructor_1(
                    __p,
                    2,
                    ParameterObject::bind(temporary!(
                        __tmp_5 = std::slice::from_raw_parts(
                            (c"two".as_ptr()),
                            (0..)
                                .take_while(|&i| *(c"two".as_ptr()).add(i) != 0)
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
            {
                let mut __tmp_6 = {
                    P::len(LvalueRef::bind(
                        &raw const (*(&raw const x.p).cast_mut().cast::<P>()),
                    ))
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_6));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*(&raw const x.p).cast_mut().cast::<P>()).n),
                ));
            }
        };
        {
            let __s = ::std::slice::from_raw_parts((c"!".as_ptr()), libc::strlen((c"!".as_ptr())))
                .to_vec();
            ((*(&raw const x.p).cast_mut().cast::<P>()).n).append_chars(&__s);
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                (&(*(&raw const x.p).cast_mut().cast::<P>()).n),
            ));
        };
        <P as Destructible>::destroy(LvalueRef::bind(
            &raw mut (*(&raw const x.p).cast_mut().cast::<P>()),
        ));
        {
            let __p: *mut CxxVector<i32> =
                ((&mut (*(&raw const x.v).cast_mut().cast::<CxxVector<i32>>())
                    as *mut CxxVector<i32>) as *mut ::libc::c_void)
                    .cast();
            Constructor::construct(
                (__p),
                (
                    (&mut (CxxInitializerList::new((&mut ([1, 2, 3]) as *const i32), 3)))
                        .bind_parameter_object(),
                ),
            );
            __p
        };
        CxxVector::push_back(
            (&mut (*(&raw const x.v).cast_mut().cast::<CxxVector<i32>>())).bind_lvalue(),
            (4),
        );
        match (({
            (*libcc2rs::cout_unsafe())
                .put((((*(&raw const x.v).cast_mut().cast::<CxxVector<i32>>()).size()) as u64));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_7,) => {
                (*__tmp_7).put((*(*(&raw const x.v).cast_mut().cast::<CxxVector<i32>>()).back()));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            &mut (*(&raw const x.v).cast_mut().cast::<CxxVector<i32>>()),
        ));
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        };
        object!(y, Cell::construct_1(9, c"nine".as_ptr()));
        let mut q: *mut P = (&mut (*(&raw const y.p).cast_mut().cast::<P>()) as *mut P);
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*q).n)));
            };
            {
                (*libcc2rs::cout_unsafe()).put(((*q).x));
            }
        };
        <P as Destructible>::destroy(LvalueRef::bind(&raw mut (*q)));
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        };
    }
    {
        object!(o, Opt::constructor_1());
        object!(r, Opt::constructor_2(5));
        match ((match (({
            (*libcc2rs::cout_unsafe()).put((o.has));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_9,) => {
                (*__tmp_9).put_str(&string_bytes(
                    (&(*Opt::operator_arrow(LvalueRef::bind(&raw mut r))).n),
                ));
                &raw mut (*__tmp_9)
            }
        } as *mut Stream),)
        {
            (__tmp_8,) => {
                (*__tmp_8).put(
                    (P::len(LvalueRef::bind(
                        &raw const (*((Opt::operator_deref(LvalueRef::bind(&raw const r))).as_ptr()
                            as *const P)),
                    ))),
                );
            }
        };
        match (
            (&mut (*Opt::operator_arrow(LvalueRef::bind(&raw mut r))).n as *mut Vec<libc::c_char>),
        ) {
            (__tmp_10,) => {
                let mut __s = ::std::slice::from_raw_parts(
                    (c"changed".as_ptr()),
                    libc::strlen((c"changed".as_ptr())),
                )
                .to_vec();
                __s.push(0);
                (*__tmp_10) = __s;
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                (&(*((Opt::operator_deref(LvalueRef::bind(&raw const r))).as_ptr() as *const P)).n),
            ));
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    object!(w, Arr::constructor_1());
    {
        (*libcc2rs::cout_unsafe()).put((w.z));
    };
    {
        let __p: *mut Vec<libc::c_char> =
            ((&mut (*(&raw const w.s).cast_mut().cast::<[Vec<libc::c_char>; 2]>())[(0) as usize]
                as *mut Vec<libc::c_char>) as *mut ::libc::c_void)
                .cast();
        (__p).write(
            std::slice::from_raw_parts(
                (c"a".as_ptr()),
                (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        __p
    };
    {
        let __p: *mut Vec<libc::c_char> =
            ((&mut (*(&raw const w.s).cast_mut().cast::<[Vec<libc::c_char>; 2]>())[(1) as usize]
                as *mut Vec<libc::c_char>) as *mut ::libc::c_void)
                .cast();
        (__p).write(
            std::slice::from_raw_parts(
                (c"bc".as_ptr()),
                (0..).take_while(|&i| *(c"bc".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
        __p
    };
    {
        match (({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                (&(*(&raw const w.s).cast_mut().cast::<[Vec<libc::c_char>; 2]>())[(0) as usize]),
            ));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_11,) => {
                (*__tmp_11).put(
                    ((((*(&raw const w.s).cast_mut().cast::<[Vec<libc::c_char>; 2]>())
                        [(1) as usize])
                        .len()
                        - 1) as u64),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    Destructible::destroy(ReferenceBinding::bind_lvalue(
        &mut (*(&raw const w.s).cast_mut().cast::<[Vec<libc::c_char>; 2]>())[(0) as usize],
    ));
    Destructible::destroy(ReferenceBinding::bind_lvalue(
        &mut (*(&raw const w.s).cast_mut().cast::<[Vec<libc::c_char>; 2]>())[(1) as usize],
    ));
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
