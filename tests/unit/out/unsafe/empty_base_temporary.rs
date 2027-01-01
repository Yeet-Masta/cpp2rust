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
pub struct It_R_ {
    __empty: EmptyObject,
}
impl It_R_ {
    pub unsafe fn self_1(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<R>> {
        let this = this.as_ptr() as *const It_R_;
        return LvalueRef::bind(&(*(derived_ptr!(this, R, __base) as *const R)));
    }
    pub unsafe fn len(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const It_R_;
        return R::n(LvalueRef::bind(
            &raw const (*((It_R_::self_1(LvalueRef::bind(this))).as_ptr() as *const R)),
        ));
    }
    pub unsafe fn operator_add(this: LvalueRef<Const<Self>>, mut k: i32) -> R {
        let this = this.as_ptr() as *const It_R_;
        let mut t: R = *((It_R_::self_1(LvalueRef::bind(this))).as_ptr() as *const R);
        t.v += k;
        return t;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const It_R_;
        return (R::n(LvalueRef::bind(
            &raw const (*((It_R_::self_1(LvalueRef::bind(this))).as_ptr() as *const R)),
        ))) != (0);
    }
    pub unsafe fn me(this: LvalueRef<Self>) -> LvalueRef<It_R_> {
        let this = this.as_ptr() as *mut It_R_;
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct R {
    pub __base: EmptyBase<It_R_>,
    pub v: i32,
}
impl R {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
    }
    pub unsafe fn n(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const R;
        return (*this).v;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Tag_ {
    __empty: EmptyObject,
}
impl Tag_ {
    pub unsafe fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Tag_;
        return 4;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct W {
    pub __base: EmptyBase<Tag_>,
    pub w: i32,
}
impl W {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W {
    fn default() -> Self {
        unsafe {
            W {
                __base: EmptyBase::new(<Tag_>::default()),
                w: 1,
            }
        }
    }
}
pub unsafe fn make_0() -> W {
    return <W>::default();
}
pub unsafe fn mk_1(mut k: i32) -> R {
    return {
        let mut __v: R = ZeroInitialization::zero_init();
        R::constructor_1(&raw mut __v, k);
        __v
    };
}
pub unsafe fn use_2(t: LvalueRef<Const<Tag_>>) -> i32 {
    let t = t.as_ptr() as *const Tag_;
    return Tag_::id(LvalueRef::bind(&raw const (*t)));
}
pub unsafe fn total_3(i: LvalueRef<Const<It_R_>>) -> i32 {
    let i = i.as_ptr() as *const It_R_;
    return It_R_::len(LvalueRef::bind(&raw const (*i)));
}
pub unsafe fn cut_4(mut w: W) -> Tag_ {
    return *(&raw const *&w.__base).cast_mut().cast::<Tag_>();
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_0: R = ZeroInitialization::zero_init());
        temporary!(__tmp_2: R = ZeroInitialization::zero_init());
        temporary!(__tmp_1: R = ZeroInitialization::zero_init());
        temporary!(__tmp_5: R = ZeroInitialization::zero_init());
        temporary!(__tmp_4: R = ZeroInitialization::zero_init());
        temporary!(__tmp_3: R = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            It_R_::len(LvalueRef::bind(
                &(*(&raw const *&(*(temporary!(__tmp_0 = mk_1(3,)))).__base)
                    .cast_mut()
                    .cast::<It_R_>()),
            )),
            It_R_::len(LvalueRef::bind(
                &(*(&raw const *&(*(temporary!(
                    __tmp_1 = It_R_::operator_add(
                        LvalueRef::bind(
                            &(*(&raw const (*(temporary!(__tmp_2 = mk_1(3,)))).__base)
                                .cast_mut()
                                .cast::<It_R_>())
                        ),
                        2,
                    )
                )))
                .__base)
                    .cast_mut()
                    .cast::<It_R_>()),
            )),
            It_R_::len(LvalueRef::bind(
                &(*(&raw const *&(*(temporary!(
                    __tmp_3 = It_R_::operator_add(
                        LvalueRef::bind(
                            &(*(&raw const (*(temporary!(
                                __tmp_4 = It_R_::operator_add(
                                    LvalueRef::bind(
                                        &(*(&raw const (*(temporary!(
                                            __tmp_5,
                                            R::constructor_1(&raw mut __tmp_5, 1)
                                        )))
                                        .__base)
                                            .cast_mut()
                                            .cast::<It_R_>())
                                    ),
                                    1,
                                )
                            )))
                            .__base)
                                .cast_mut()
                                .cast::<It_R_>())
                        ),
                        1,
                    )
                )))
                .__base)
                    .cast_mut()
                    .cast::<It_R_>()),
            )),
        )
    };
    {
        temporary!(__tmp_6: W = ZeroInitialization::zero_init());
        temporary!(__tmp_7: W = ZeroInitialization::zero_init());
        temporary!(__tmp_8: W = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            Tag_::id(LvalueRef::bind(
                &(*(&raw const *&(*(temporary!(__tmp_6 = make_0()))).__base)
                    .cast_mut()
                    .cast::<Tag_>()),
            )),
            Tag_::id(LvalueRef::bind(
                &(*(&raw const *&(*(temporary!(__tmp_7 = <W>::default()))).__base)
                    .cast_mut()
                    .cast::<Tag_>()),
            )),
            use_2(LvalueRef::bind(
                &(*(&raw const (*(temporary!(__tmp_8 = make_0()))).__base)
                    .cast_mut()
                    .cast::<Tag_>()),
            )),
        )
    };
    {
        temporary!(__tmp_9: R = ZeroInitialization::zero_init());
        temporary!(__tmp_11: R = ZeroInitialization::zero_init());
        temporary!(__tmp_10: R = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            total_3(LvalueRef::bind(
                &(*(&raw const (*(temporary!(__tmp_9 = mk_1(7,)))).__base)
                    .cast_mut()
                    .cast::<It_R_>()),
            )),
            total_3(LvalueRef::bind(
                &(*(&raw const (*(temporary!(
                    __tmp_10 = It_R_::operator_add(
                        LvalueRef::bind(
                            &(*(&raw const (*(temporary!(
                                __tmp_11,
                                R::constructor_1(&raw mut __tmp_11, 8)
                            )))
                            .__base)
                                .cast_mut()
                                .cast::<It_R_>())
                        ),
                        1,
                    )
                )))
                .__base)
                    .cast_mut()
                    .cast::<It_R_>()),
            )),
        )
    };
    if {
        temporary!(__tmp_12: R = ZeroInitialization::zero_init());
        It_R_::to_bool(LvalueRef::bind(
            &(*(&raw const (*(temporary!(__tmp_12 = mk_1(1,)))).__base)
                .cast_mut()
                .cast::<It_R_>()),
        ))
    } {
        libc::puts(c"yes".as_ptr());
    }
    let mut t: Tag_ = *(&raw const *&make_0().__base).cast_mut().cast::<Tag_>();
    let mut u: Tag_ = cut_4(<W>::default());
    {
        temporary!(__tmp_13: Tag_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            Tag_::id(LvalueRef::bind(&raw const t)),
            Tag_::id(LvalueRef::bind(&raw const u)),
            Tag_::id(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_13 = *(&raw const *&<W>::default().__base)
                        .cast_mut()
                        .cast::<Tag_>()
                ))),
            )),
        )
    };
    let mut s: i32 = {
        temporary!(__tmp_14: R = ZeroInitialization::zero_init());
        It_R_::len(LvalueRef::bind(
            &raw const (*((It_R_::me(LvalueRef::bind(
                &mut (*(&raw const *&(*(temporary!(__tmp_14 = mk_1(2,)))).__base)
                    .cast_mut()
                    .cast::<It_R_>()),
            )))
            .as_ptr() as *mut It_R_)),
        ))
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, s);
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
