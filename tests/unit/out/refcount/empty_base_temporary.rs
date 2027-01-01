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
pub struct It_R_ {}
impl It_R_ {
    pub fn self_1(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<R>> {
        let this = this.const_cast();
        return LvalueRef::bind(((this).clone()).derived_ptr::<R>(offset_of_field!(R, __base)));
    }
    pub fn len(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return {
            R::n(LvalueRef::bind(
                ({ It_R_::self_1(LvalueRef::bind(this.clone())) }).const_cast(),
            ))
        };
    }
    pub fn operator_add(this: LvalueRef<Const<Self>>, mut k: i32) -> R {
        let this = this.const_cast();
        let mut t: R = *({ It_R_::self_1(LvalueRef::bind(this.clone())) })
            .const_cast()
            .upgrade()
            .deref();
        t.v += k;
        return t;
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ({
            R::n(LvalueRef::bind(
                ({ It_R_::self_1(LvalueRef::bind(this.clone())) }).const_cast(),
            ))
        }) != 0;
    }
    pub fn me(this: LvalueRef<Self>) -> LvalueRef<It_R_> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct R {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: It_R_,
    #[offset(0)]
    pub v: i32,
}
impl R {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, __base).write(<It_R_>::default());
        field!(this, v).write(v);
    }
    pub fn n(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, v).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Tag_ {}
impl Tag_ {
    pub fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return 4;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct W {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Tag_,
    #[offset(0)]
    pub w: i32,
}
impl W {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for W {
    fn default() -> Self {
        {
            W {
                __base: <Tag_>::default(),
                w: 1,
            }
        }
    }
}
pub fn make_0() -> W {
    return <W>::default();
}
pub fn mk_1(mut k: i32) -> R {
    return {
        let __v: Value<R> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        R::constructor_1(__v.as_pointer(), k);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn use_2(t: LvalueRef<Const<Tag_>>) -> i32 {
    let t = t.const_cast();
    return { Tag_::id(LvalueRef::bind((t).clone())) };
}
pub fn total_3(i: LvalueRef<Const<It_R_>>) -> i32 {
    let i = i.const_cast();
    return { It_R_::len(LvalueRef::bind((i).clone())) };
}
pub fn cut_4(w: W) -> Tag_ {
    let w: Value<W> = Rc::new(RefCell::new(w));
    return { (*w.borrow()).__base };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_1: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            {
                It_R_::len(LvalueRef::bind(
                    match temporary!(__tmp_1 = Rc::new(RefCell::new({ mk_1(3,) }))) {
                        __tmp_0 => field_ptr!(__tmp_0, __base),
                    },
                ))
            },
            {
                It_R_::len(LvalueRef::bind(
                    match temporary!(
                        __tmp_3 = Rc::new(RefCell::new({
                            It_R_::operator_add(
                                LvalueRef::bind(
                                    match temporary!(__tmp_5 = Rc::new(RefCell::new({ mk_1(3,) })))
                                    {
                                        __tmp_4 => field_ptr!(__tmp_4, __base),
                                    },
                                ),
                                2,
                            )
                        }))
                    ) {
                        __tmp_2 => field_ptr!(__tmp_2, __base),
                    },
                ))
            },
            {
                It_R_::len(LvalueRef::bind(
                    match temporary!(
                        __tmp_7 = Rc::new(RefCell::new({
                            It_R_::operator_add(
                                LvalueRef::bind(
                                    match temporary!(
                                        __tmp_9 = Rc::new(RefCell::new({
                                            It_R_::operator_add(
                                                LvalueRef::bind(
                                                    match temporary!(
                                                        __tmp_11,
                                                        R::constructor_1(__tmp_11.as_pointer(), 1)
                                                    ) {
                                                        __tmp_10 => field_ptr!(__tmp_10, __base),
                                                    },
                                                ),
                                                1,
                                            )
                                        }))
                                    ) {
                                        __tmp_8 => field_ptr!(__tmp_8, __base),
                                    },
                                ),
                                1,
                            )
                        }))
                    ) {
                        __tmp_6 => field_ptr!(__tmp_6, __base),
                    },
                ))
            }
        )
    };
    {
        temporary!(__tmp_13: Value<W > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<W > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<W > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            {
                Tag_::id(LvalueRef::bind(
                    match temporary!(__tmp_13 = Rc::new(RefCell::new({ make_0() }))) {
                        __tmp_12 => field_ptr!(__tmp_12, __base),
                    },
                ))
            },
            {
                Tag_::id(LvalueRef::bind(
                    match temporary!(__tmp_15 = Rc::new(RefCell::new(<W>::default()))) {
                        __tmp_14 => field_ptr!(__tmp_14, __base),
                    },
                ))
            },
            {
                use_2(LvalueRef::bind(
                    match temporary!(__tmp_17 = Rc::new(RefCell::new({ make_0() }))) {
                        __tmp_16 => field_ptr!(__tmp_16, __base),
                    },
                ))
            }
        )
    };
    {
        temporary!(__tmp_19: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            {
                total_3(LvalueRef::bind(
                    match temporary!(__tmp_19 = Rc::new(RefCell::new({ mk_1(7,) }))) {
                        __tmp_18 => field_ptr!(__tmp_18, __base),
                    },
                ))
            },
            {
                total_3(LvalueRef::bind(
                    match temporary!(
                        __tmp_21 = Rc::new(RefCell::new({
                            It_R_::operator_add(
                                LvalueRef::bind(
                                    match temporary!(
                                        __tmp_23,
                                        R::constructor_1(__tmp_23.as_pointer(), 8)
                                    ) {
                                        __tmp_22 => field_ptr!(__tmp_22, __base),
                                    },
                                ),
                                1,
                            )
                        }))
                    ) {
                        __tmp_20 => field_ptr!(__tmp_20, __base),
                    },
                ))
            }
        )
    };
    if {
        temporary!(__tmp_25: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            It_R_::to_bool(LvalueRef::bind(
                match temporary!(__tmp_25 = Rc::new(RefCell::new({ mk_1(1,) }))) {
                    __tmp_24 => field_ptr!(__tmp_24, __base),
                },
            ))
        }
    } {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"yes")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    let t: Value<Tag_> = Rc::new(RefCell::new({ ({ make_0() }).__base }));
    let u: Value<Tag_> = Rc::new(RefCell::new({ cut_4(<W>::default()) }));
    {
        temporary!(__tmp_26: Value<Tag_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            { Tag_::id(LvalueRef::bind(t.as_pointer()),) },
            { Tag_::id(LvalueRef::bind(u.as_pointer()),) },
            {
                Tag_::id(LvalueRef::bind(temporary!(
                    __tmp_26 = Rc::new(RefCell::new({ <W>::default().__base }))
                )))
            }
        )
    };
    let mut s: i32 = {
        temporary!(__tmp_28: Value<R > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            It_R_::len(LvalueRef::bind(
                ({
                    It_R_::me(LvalueRef::bind(
                        match temporary!(__tmp_28 = Rc::new(RefCell::new({ mk_1(2,) }))) {
                            __tmp_27 => field_ptr!(__tmp_27, __base),
                        },
                    ))
                })
                .as_pointer(),
            ))
        }
    };
    printf!(b"%d\n", s);
    0
}
pub fn __cpp2rust_init_globals() {}
