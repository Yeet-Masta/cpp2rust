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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Log {
    pub os: Stream,
    pub n: i32,
}
impl Log {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Log>) {
        let _a0 = _a0.as_ptr() as *mut Log;
        (&raw mut (*this).os).write(((*_a0).os).take());
        (&raw mut (*this).n).write((*_a0).n);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).os).write(Stream::from_bytes(Vec::new(), Stream::OUT));
        (&raw mut (*this).n).write(0);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Src {
    pub in_: Stream,
}
impl Src {
    pub unsafe fn constructor_1(this: *mut Self, s: LvalueRef<Const<Vec<libc::c_char>>>) {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).in_).write(Stream::from_bytes(
            string_bytes(&(*s)),
            (Stream::IN) | Stream::IN,
        ));
    }
    pub unsafe fn next(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Src;
        let mut x: i32 = -1_i32;
        {
            ((*this).in_).extract(&mut x);
        };
        return x;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Src>) {
        let _a0 = _a0.as_ptr() as *mut Src;
        (&raw mut (*this).in_).write(((*_a0).in_).take());
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: Stream = {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_0 = std::slice::from_raw_parts(
                        c"1 2".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"1 2".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::OUT) | (Stream::IN),
        )
    };
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut x: i32 = 0_i32;
    {
        (s).extract(&mut x);
    };
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: Stream = ZeroInitialization::zero_init());
        {
            s = (*(temporary!(
                __tmp_1 = Stream::from_bytes(
                    string_bytes(
                        &(*temporary!(
                            __tmp_2 = std::slice::from_raw_parts(
                                c"7 8".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"7 8".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        ))
                    ),
                    (Stream::OUT) | (Stream::IN)
                )
            )))
            .take();
        }
    };
    {
        (s).extract(&mut x);
    };
    {
        (*libcc2rs::cout_unsafe()).put(x);
    };
    let mut t: Stream = Stream::from_bytes(Vec::new(), Stream::IN | Stream::OUT);
    let _dtor_t = DestroyGuard::new(&raw mut t);
    {
        (t).put_c_str((c"tt".as_ptr()) as *const libc::c_char);
    };
    ::std::mem::swap(&mut s, &mut t);
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                &(*temporary!(__tmp_3 = bytes_to_string((s).contents().to_vec()))),
            ));
        }
    };
    {
        (t).extract(&mut x);
    };
    {
        (*libcc2rs::cout_unsafe()).put(x);
    };
    ::std::mem::swap(&mut s, &mut t);
    {
        temporary!(__tmp_4: Stream = ZeroInitialization::zero_init());
        {
            s = (*(temporary!(__tmp_4 = Stream::from_bytes(Vec::new(), Stream::IN | Stream::OUT))))
                .take();
        }
    };
    {
        (s).put_c_str((c"new".as_ptr()) as *const libc::c_char);
    };
    {
        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    &(*temporary!(__tmp_5 = bytes_to_string((s).contents().to_vec()))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(a, Log::constructor_1());
    object!(b, Log::constructor_1());
    {
        {
            (a.os).put_c_str((c"abc".as_ptr()) as *const libc::c_char);
        };
        {
            (a.os).put(1);
        }
    };
    a.n = 3;
    assign!(b = RvalueRef(a));
    {
        (b.os).put_c_str((c"+".as_ptr()) as *const libc::c_char);
    };
    {
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                        &(*temporary!(__tmp_6 = bytes_to_string((b.os).contents().to_vec()))),
                    ));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(b.n);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(c, Log::constructor_3(RvalueRef::bind(&mut b)));
    {
        temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    &(*temporary!(__tmp_7 = bytes_to_string((c.os).contents().to_vec()))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    swap((&mut a).bind_lvalue(), (&mut c).bind_lvalue());
    {
        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ({
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    &(*temporary!(__tmp_9 = bytes_to_string((a.os).contents().to_vec()))),
                ));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_8,) => {
                    (*__tmp_8).put_str(&string_bytes(
                        &(*temporary!(__tmp_10 = bytes_to_string((c.os).contents().to_vec()))),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(v, CxxVector<Src>, |v| Constructor::construct(v, ()));
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (c"4 5".as_ptr().cast::<[libc::c_char; 4]>() as *const [libc::c_char; 4],),
    );
    &mut *CxxVector::emplace_back(
        (&mut v).bind_lvalue(),
        (c"6".as_ptr().cast::<[libc::c_char; 2]>() as *const [libc::c_char; 2],),
    );
    {
        temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: Src = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_11,
                Src::constructor_1(
                    &raw mut __tmp_11,
                    LvalueRef::bind(temporary!(
                        __tmp_12 = std::slice::from_raw_parts(
                            c"9 10".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"9 10".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    ))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        let mut __begin1: RandomAccessIterator<Src> = (v).begin();
        let mut __end1: RandomAccessIterator<Src> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut Src =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Src));
            {
                {
                    let mut __tmp_13 = { Src::next(LvalueRef::bind(&raw mut (*e))) };
                    (*libcc2rs::cout_unsafe()).put(__tmp_13);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        temporary!(__tmp_14: RandomAccessIterator<Src> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_14,
                Constructor::construct(
                    &raw mut __tmp_14,
                    ((&mut ((v).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        match ({
            let mut __tmp_16 = { Src::next(LvalueRef::bind(&raw mut (*(v).element(0_usize)))) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_16);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_15,) => {
                (*__tmp_15).put(Src::next(LvalueRef::bind(&raw mut (*(v).element(1_usize)))));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut i1: Stream = {
        temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_17 = std::slice::from_raw_parts(
                        c"a b".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"a b".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_i1 = DestroyGuard::new(&raw mut i1);
    let mut i2: Stream = Stream::from_bytes(Vec::new(), Stream::IN);
    let _dtor_i2 = DestroyGuard::new(&raw mut i2);
    {
        i2 = (i1).take();
    };
    let mut w: Vec<libc::c_char> = vec![0];
    let _dtor_w = DestroyGuard::new(&raw mut w);
    {
        (i2).extract_string(&mut w);
    };
    {
        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&w));
    };
    {
        temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: Stream = ZeroInitialization::zero_init());
        {
            i2 = (*(temporary!(
                __tmp_18 = Stream::from_bytes(
                    string_bytes(
                        &(*temporary!(
                            __tmp_19 = std::slice::from_raw_parts(
                                c"zz".as_ptr(),
                                (0..).take_while(|&i| *(c"zz".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        ))
                    ),
                    (Stream::IN) | Stream::IN
                )
            )))
            .take();
        }
    };
    {
        (i2).extract_string(&mut w);
    };
    {
        match ({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&w));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_20,) => {
                (*__tmp_20).put((i2).is_eof());
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<Src>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Src {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Src>;
    return <CxxAllocator<Src> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<Src>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Src>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Src>() as u64) as usize;
}
pub unsafe fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<Src>>,
    mut object: *mut Src,
    args: RvalueRef<Src>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Src>;
    let args = args.as_ptr() as *mut Src;
    {
        let __p: *mut Src = (object as *mut ::libc::c_void).cast();
        Src::constructor_4(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_destroy_4(_a0: LvalueRef<CxxAllocator<Src>>, mut object: *mut Src) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Src>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (*const [libc::c_char; 4],), OrphanRuleMarker>
    for Src
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (*const [libc::c_char; 4],),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        {
            temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
            &({
                let __p: *mut Self = (p as *mut ::libc::c_void).cast();
                Src::constructor_1(
                    __p,
                    LvalueRef::bind(temporary!(
                        __tmp_21 = {
                            let mut __tmp_22 = { (*args).as_ptr() };
                            std::slice::from_raw_parts(
                                __tmp_22,
                                (0..).take_while(|&i| *(__tmp_22).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                );
                __p
            })
        };
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (*const [libc::c_char; 2],), OrphanRuleMarker>
    for Src
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (*const [libc::c_char; 2],),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        {
            temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
            &({
                let __p: *mut Self = (p as *mut ::libc::c_void).cast();
                Src::constructor_1(
                    __p,
                    LvalueRef::bind(temporary!(
                        __tmp_23 = {
                            let mut __tmp_24 = { (*args).as_ptr() };
                            std::slice::from_raw_parts(
                                __tmp_24,
                                (0..).take_while(|&i| *(__tmp_24).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    )),
                );
                __p
            })
        };
    }
}
impl Constructor<(RvalueRef<Self>,)> for Log {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Log::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Src {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Src::constructor_4(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
