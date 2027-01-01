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
#[byte_size(256)]
pub struct Buf_std_basic_string_char___8_ {
    #[offset(0)]
    #[byte_size(256)]
    #[array_len(256)]
    chars: Box<[i8]>,
}
impl Buf_std_basic_string_char___8_ {
    pub fn data(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return array_field_ptr!(this, chars).reinterpret_cast::<Vec<i8>>();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Buf_unsigned_int__4_ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(16)]
    chars: Box<[i8]>,
}
impl Buf_unsigned_int__4_ {
    pub fn data(this: LvalueRef<Self>) -> Ptr<u32> {
        let this = this.as_pointer();
        return array_field_ptr!(this, chars).reinterpret_cast::<u32>();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(80)]
pub struct Buf_std_pair_std_basic_string_char___int___2_ {
    #[offset(0)]
    #[byte_size(80)]
    #[array_len(80)]
    chars: Box<[i8]>,
}
impl Buf_std_pair_std_basic_string_char___int___2_ {
    pub fn data(this: LvalueRef<Self>) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.as_pointer();
        return array_field_ptr!(this, chars).reinterpret_cast::<(Value<Vec<i8>>, Value<i32>)>();
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(280)]
pub struct SV_std_basic_string_char___8_ {
    #[offset(0)]
    #[byte_size(8)]
    ptr: Ptr<Vec<i8>>,
    #[offset(8)]
    size: usize,
    #[offset(16)]
    cap: usize,
    #[offset(24)]
    #[byte_size(256)]
    st: Buf_std_basic_string_char___8_,
}
impl SV_std_basic_string_char___8_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, ptr).write(Ptr::<Vec<i8>>::null());
        field!(this, size).write(0_usize);
        field!(this, cap).write(0_usize);
        field!(this, st).write(<Buf_std_basic_string_char___8_>::default());
        let __rhs =
            ({ Buf_std_basic_string_char___8_::data(LvalueRef::bind(field_ptr!(this, st))) });
        field!(this, ptr).write(__rhs);
        field!(this, cap).write((8_u64 as usize));
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<SV_std_basic_string_char___8_>) {
        let o = o.as_pointer();
        SV_std_basic_string_char___8_::constructor_1(this.clone());
        assign!(*this = RvalueRef(o));
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size).read()) {
                'for_body: {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                        field!(this, ptr).cloned().offset((i) as isize),
                    ));
                }
                i.postfix_inc();
            }
        }
        field!(this, size).write(0_usize);
    }
    pub fn reserve(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if (n > field!(this, cap).read()) {
            let mut t: usize = if (field!(this, cap).read() != 0) {
                field!(this, cap).read()
            } else {
                1_usize
            };
            if (t < (8_u64 as usize)) {
                t = (8_u64 as usize);
            }
            'loop_: while (t < n) {
                t <<= 1;
            }
            let mut nb: Ptr<Vec<i8>> = if (t > (8_u64 as usize)) {
                libcc2rs::c_malloc(((t as u64).wrapping_mul((32usize as u64)) as usize))
                    .reinterpret_cast::<Vec<i8>>()
            } else {
                ({ Buf_std_basic_string_char___8_::data(LvalueRef::bind(field_ptr!(this, st))) })
            };
            if ({ (nb).clone() } != { field!(this, ptr).cloned() }) {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while (i < field!(this, size).read()) {
                        'for_body: {
                            {
                                let __p = ((nb.offset((i) as isize)).to_any())
                                    .reinterpret_cast::<Vec<i8>>();
                                (__p.clone()).write(
                                    elem!(field!(this, ptr).cloned(), i)
                                        .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                                );
                                __p
                            };
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                field!(this, ptr).cloned().offset((i) as isize),
                            ));
                        }
                        i.postfix_inc();
                    }
                }
            }
            if ({ field!(this, ptr).cloned() } != {
                ({ Buf_std_basic_string_char___8_::data(LvalueRef::bind(field_ptr!(this, st))) })
            }) {
                libcc2rs::c_free(((field!(this, ptr).cloned()).to_any()));
            }
            field!(this, ptr).write((nb).clone());
            field!(this, cap).write(t);
        }
    }
    pub fn push_back_8(this: LvalueRef<Self>, t: RvalueRef<Vec<i8>>) {
        let this = this.as_pointer();
        let t = t.as_pointer();
        ({
            SV_std_basic_string_char___8_::reserve(
                LvalueRef::bind(this.clone()),
                (field!(this, size).read()).wrapping_add(1_usize),
            )
        });
        {
            let __p = ((field!(this, ptr)
                .cloned()
                .offset((field!(this, size).read()) as isize))
            .to_any())
            .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(t.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        };
        field!(this, size).with_mut(|__v| __v.postfix_inc());
    }
    pub fn begin(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return field!(this, ptr).cloned();
    }
    pub fn end(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return field!(this, ptr)
            .cloned()
            .offset((field!(this, size).read()) as isize);
    }
    pub fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size).read();
    }
}
impl MoveAssignable for SV_std_basic_string_char___8_ {
    fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<SV_std_basic_string_char___8_>,
    ) -> LvalueRef<SV_std_basic_string_char___8_> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        ({ SV_std_basic_string_char___8_::clear(LvalueRef::bind(this.clone())) });
        if ({ field!(o, ptr).cloned() } != {
            ({ Buf_std_basic_string_char___8_::data(LvalueRef::bind(field_ptr!(o, st))) })
        }) {
            if ({ field!(this, ptr).cloned() } != {
                ({ Buf_std_basic_string_char___8_::data(LvalueRef::bind(field_ptr!(this, st))) })
            }) {
                libcc2rs::c_free(((field!(this, ptr).cloned()).to_any()));
            }
            field!(this, ptr).write(field!(o, ptr).cloned());
            field!(this, size).write(field!(o, size).read());
            field!(this, cap).write(field!(o, cap).read());
            field!(o, ptr).write(Ptr::<Vec<i8>>::null());
            let __rhs = {
                field!(o, cap).write(0_usize);
                field!(o, cap).read()
            };
            field!(o, size).write(__rhs);
        } else {
            ({
                SV_std_basic_string_char___8_::reserve(
                    LvalueRef::bind(this.clone()),
                    field!(o, size).read(),
                )
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while ({ i } < { field!(o, size).read() }) {
                    'for_body: {
                        {
                            let __p = ((field!(this, ptr).cloned().offset((i) as isize)).to_any())
                                .reinterpret_cast::<Vec<i8>>();
                            (__p.clone()).write(
                                elem!(field!(o, ptr).cloned(), i)
                                    .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                            );
                            __p
                        };
                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                            field!(o, ptr).cloned().offset((i) as isize),
                        ));
                    }
                    i.postfix_inc();
                }
            }
            field!(this, size).write(field!(o, size).read());
            field!(o, size).write(0_usize);
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for SV_std_basic_string_char___8_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ SV_std_basic_string_char___8_::clear(LvalueRef::bind(this.clone())) });
        if ({ field!(this, ptr).cloned() } != {
            ({ Buf_std_basic_string_char___8_::data(LvalueRef::bind(field_ptr!(this, st))) })
        }) {
            libcc2rs::c_free(((field!(this, ptr).cloned()).to_any()));
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct SV_unsigned_int__4_ {
    #[offset(0)]
    #[byte_size(8)]
    ptr: Ptr<u32>,
    #[offset(8)]
    size: usize,
    #[offset(16)]
    cap: usize,
    #[offset(24)]
    #[byte_size(16)]
    st: Buf_unsigned_int__4_,
}
impl SV_unsigned_int__4_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, ptr).write(Ptr::<u32>::null());
        field!(this, size).write(0_usize);
        field!(this, cap).write(0_usize);
        field!(this, st).write(<Buf_unsigned_int__4_>::default());
        let __rhs = ({ Buf_unsigned_int__4_::data(LvalueRef::bind(field_ptr!(this, st))) });
        field!(this, ptr).write(__rhs);
        field!(this, cap).write((4_u64 as usize));
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<SV_unsigned_int__4_>) {
        let o = o.as_pointer();
        SV_unsigned_int__4_::constructor_1(this.clone());
        assign!(*this = RvalueRef(o));
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size).read()) {
                'for_body: {}
                i.postfix_inc();
            }
        }
        field!(this, size).write(0_usize);
    }
    pub fn reserve(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if (n > field!(this, cap).read()) {
            let mut t: usize = if (field!(this, cap).read() != 0) {
                field!(this, cap).read()
            } else {
                1_usize
            };
            if (t < (4_u64 as usize)) {
                t = (4_u64 as usize);
            }
            'loop_: while (t < n) {
                t <<= 1;
            }
            let mut nb: Ptr<u32> = if (t > (4_u64 as usize)) {
                libcc2rs::c_malloc(
                    ((t as u64).wrapping_mul((::std::mem::size_of::<u32>() as u64)) as usize),
                )
                .reinterpret_cast::<u32>()
            } else {
                ({ Buf_unsigned_int__4_::data(LvalueRef::bind(field_ptr!(this, st))) })
            };
            if ({ (nb).clone() } != { field!(this, ptr).cloned() }) {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while (i < field!(this, size).read()) {
                        'for_body: {
                            {
                                let __p =
                                    ((nb.offset((i) as isize)).to_any()).reinterpret_cast::<u32>();
                                (__p.clone()).write((elem!(field!(this, ptr).cloned(), i).read()));
                                __p
                            };
                        }
                        i.postfix_inc();
                    }
                }
            }
            if ({ field!(this, ptr).cloned() } != {
                ({ Buf_unsigned_int__4_::data(LvalueRef::bind(field_ptr!(this, st))) })
            }) {
                libcc2rs::c_free(((field!(this, ptr).cloned()).to_any()));
            }
            field!(this, ptr).write((nb).clone());
            field!(this, cap).write(t);
        }
    }
    pub fn push_back_8(this: LvalueRef<Self>, t: RvalueRef<u32>) {
        let this = this.as_pointer();
        let t = t.as_pointer();
        ({
            SV_unsigned_int__4_::reserve(
                LvalueRef::bind(this.clone()),
                (field!(this, size).read()).wrapping_add(1_usize),
            )
        });
        {
            let __p = ((field!(this, ptr)
                .cloned()
                .offset((field!(this, size).read()) as isize))
            .to_any())
            .reinterpret_cast::<u32>();
            (__p.clone()).write((t.read()));
            __p
        };
        field!(this, size).with_mut(|__v| __v.postfix_inc());
    }
    pub fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size).read();
    }
}
impl MoveAssignable for SV_unsigned_int__4_ {
    fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<SV_unsigned_int__4_>,
    ) -> LvalueRef<SV_unsigned_int__4_> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        ({ SV_unsigned_int__4_::clear(LvalueRef::bind(this.clone())) });
        if ({ field!(o, ptr).cloned() } != {
            ({ Buf_unsigned_int__4_::data(LvalueRef::bind(field_ptr!(o, st))) })
        }) {
            if ({ field!(this, ptr).cloned() } != {
                ({ Buf_unsigned_int__4_::data(LvalueRef::bind(field_ptr!(this, st))) })
            }) {
                libcc2rs::c_free(((field!(this, ptr).cloned()).to_any()));
            }
            field!(this, ptr).write(field!(o, ptr).cloned());
            field!(this, size).write(field!(o, size).read());
            field!(this, cap).write(field!(o, cap).read());
            field!(o, ptr).write(Ptr::<u32>::null());
            let __rhs = {
                field!(o, cap).write(0_usize);
                field!(o, cap).read()
            };
            field!(o, size).write(__rhs);
        } else {
            ({
                SV_unsigned_int__4_::reserve(LvalueRef::bind(this.clone()), field!(o, size).read())
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while ({ i } < { field!(o, size).read() }) {
                    'for_body: {
                        {
                            let __p = ((field!(this, ptr).cloned().offset((i) as isize)).to_any())
                                .reinterpret_cast::<u32>();
                            (__p.clone()).write((elem!(field!(o, ptr).cloned(), i).read()));
                            __p
                        };
                    }
                    i.postfix_inc();
                }
            }
            field!(this, size).write(field!(o, size).read());
            field!(o, size).write(0_usize);
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for SV_unsigned_int__4_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ SV_unsigned_int__4_::clear(LvalueRef::bind(this.clone())) });
        if ({ field!(this, ptr).cloned() } != {
            ({ Buf_unsigned_int__4_::data(LvalueRef::bind(field_ptr!(this, st))) })
        }) {
            libcc2rs::c_free(((field!(this, ptr).cloned()).to_any()));
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(104)]
pub struct SV_std_pair_std_basic_string_char___int___2_ {
    #[offset(0)]
    #[byte_size(8)]
    ptr: Ptr<(Value<Vec<i8>>, Value<i32>)>,
    #[offset(8)]
    size: usize,
    #[offset(16)]
    cap: usize,
    #[offset(24)]
    #[byte_size(80)]
    st: Buf_std_pair_std_basic_string_char___int___2_,
}
impl SV_std_pair_std_basic_string_char___int___2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, ptr).write(Ptr::<(Value<Vec<i8>>, Value<i32>)>::null());
        field!(this, size).write(0_usize);
        field!(this, cap).write(0_usize);
        field!(this, st).write(<Buf_std_pair_std_basic_string_char___int___2_>::default());
        let __rhs = ({
            Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(field_ptr!(
                this, st
            )))
        });
        field!(this, ptr).write(__rhs);
        field!(this, cap).write((2_u64 as usize));
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        o: RvalueRef<SV_std_pair_std_basic_string_char___int___2_>,
    ) {
        let o = o.as_pointer();
        SV_std_pair_std_basic_string_char___int___2_::constructor_1(this.clone());
        assign!(*this = RvalueRef(o));
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size).read()) {
                'for_body: {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                        field!(this, ptr).cloned().offset((i) as isize),
                    ));
                }
                i.postfix_inc();
            }
        }
        field!(this, size).write(0_usize);
    }
    pub fn reserve(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if (n > field!(this, cap).read()) {
            let mut t: usize = if (field!(this, cap).read() != 0) {
                field!(this, cap).read()
            } else {
                1_usize
            };
            if (t < (2_u64 as usize)) {
                t = (2_u64 as usize);
            }
            'loop_: while (t < n) {
                t <<= 1;
            }
            let mut nb: Ptr<(Value<Vec<i8>>, Value<i32>)> = if (t > (2_u64 as usize)) {
                libcc2rs::c_malloc(((t as u64).wrapping_mul((40usize as u64)) as usize))
                    .reinterpret_cast::<(Value<Vec<i8>>, Value<i32>)>()
            } else {
                ({
                    Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(
                        field_ptr!(this, st),
                    ))
                })
            };
            if ({ (nb).clone() } != { field!(this, ptr).cloned() }) {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while (i < field!(this, size).read()) {
                        'for_body: {
                            {
                                let __p = ((nb.offset((i) as isize)).to_any()).reinterpret_cast::<(
                                    Value<Vec<i8>>,
                                    Value<i32>,
                                )>(
                                );
                                Constructor::construct(
                                    (__p.clone()),
                                    ((field!(this, ptr).cloned().offset((i) as isize))
                                        .bind_rvalue(),),
                                );
                                __p
                            };
                            Destructible::destroy(ReferenceBinding::bind_lvalue(
                                field!(this, ptr).cloned().offset((i) as isize),
                            ));
                        }
                        i.postfix_inc();
                    }
                }
            }
            if ({ field!(this, ptr).cloned() } != {
                ({
                    Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(
                        field_ptr!(this, st),
                    ))
                })
            }) {
                libcc2rs::c_free(((field!(this, ptr).cloned()).to_any()));
            }
            field!(this, ptr).write((nb).clone());
            field!(this, cap).write(t);
        }
    }
    pub fn push_back_8(this: LvalueRef<Self>, t: RvalueRef<(Value<Vec<i8>>, Value<i32>)>) {
        let this = this.as_pointer();
        let t = t.as_pointer();
        ({
            SV_std_pair_std_basic_string_char___int___2_::reserve(
                LvalueRef::bind(this.clone()),
                (field!(this, size).read()).wrapping_add(1_usize),
            )
        });
        {
            let __p = ((field!(this, ptr)
                .cloned()
                .offset((field!(this, size).read()) as isize))
            .to_any())
            .reinterpret_cast::<(Value<Vec<i8>>, Value<i32>)>();
            Constructor::construct((__p.clone()), (((t).clone()).bind_rvalue(),));
            __p
        };
        field!(this, size).with_mut(|__v| __v.postfix_inc());
    }
    pub fn begin(this: LvalueRef<Self>) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.as_pointer();
        return field!(this, ptr).cloned();
    }
    pub fn end(this: LvalueRef<Self>) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.as_pointer();
        return field!(this, ptr)
            .cloned()
            .offset((field!(this, size).read()) as isize);
    }
}
impl MoveAssignable for SV_std_pair_std_basic_string_char___int___2_ {
    fn move_assign(
        this: LvalueRef<Self>,
        o: RvalueRef<SV_std_pair_std_basic_string_char___int___2_>,
    ) -> LvalueRef<SV_std_pair_std_basic_string_char___int___2_> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        ({ SV_std_pair_std_basic_string_char___int___2_::clear(LvalueRef::bind(this.clone())) });
        if ({ field!(o, ptr).cloned() } != {
            ({
                Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(field_ptr!(
                    o, st
                )))
            })
        }) {
            if ({ field!(this, ptr).cloned() } != {
                ({
                    Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(
                        field_ptr!(this, st),
                    ))
                })
            }) {
                libcc2rs::c_free(((field!(this, ptr).cloned()).to_any()));
            }
            field!(this, ptr).write(field!(o, ptr).cloned());
            field!(this, size).write(field!(o, size).read());
            field!(this, cap).write(field!(o, cap).read());
            field!(o, ptr).write(Ptr::<(Value<Vec<i8>>, Value<i32>)>::null());
            let __rhs = {
                field!(o, cap).write(0_usize);
                field!(o, cap).read()
            };
            field!(o, size).write(__rhs);
        } else {
            ({
                SV_std_pair_std_basic_string_char___int___2_::reserve(
                    LvalueRef::bind(this.clone()),
                    field!(o, size).read(),
                )
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while ({ i } < { field!(o, size).read() }) {
                    'for_body: {
                        {
                            let __p = ((field!(this, ptr).cloned().offset((i) as isize)).to_any())
                                .reinterpret_cast::<(Value<Vec<i8>>, Value<i32>)>();
                            Constructor::construct(
                                (__p.clone()),
                                ((field!(o, ptr).cloned().offset((i) as isize)).bind_rvalue(),),
                            );
                            __p
                        };
                        Destructible::destroy(ReferenceBinding::bind_lvalue(
                            field!(o, ptr).cloned().offset((i) as isize),
                        ));
                    }
                    i.postfix_inc();
                }
            }
            field!(this, size).write(field!(o, size).read());
            field!(o, size).write(0_usize);
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for SV_std_pair_std_basic_string_char___int___2_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ SV_std_pair_std_basic_string_char___int___2_::clear(LvalueRef::bind(this.clone())) });
        if ({ field!(this, ptr).cloned() } != {
            ({
                Buf_std_pair_std_basic_string_char___int___2_::data(LvalueRef::bind(field_ptr!(
                    this, st
                )))
            })
        }) {
            libcc2rs::c_free(((field!(this, ptr).cloned()).to_any()));
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(432)]
pub struct IR {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(280)]
    pub ext: SV_std_basic_string_char___8_,
    #[offset(288)]
    #[byte_size(40)]
    pub nums: SV_unsigned_int__4_,
    #[offset(328)]
    #[byte_size(104)]
    pub pairs: SV_std_pair_std_basic_string_char___int___2_,
}
impl IR {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<IR>) {
        let _a0 = _a0.as_pointer();
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
        SV_std_basic_string_char___8_::constructor_2(
            field_ptr!(this, ext),
            RvalueRef::bind(field_ptr!(_a0, ext)),
        );
        SV_unsigned_int__4_::constructor_2(
            field_ptr!(this, nums),
            RvalueRef::bind(field_ptr!(_a0, nums)),
        );
        SV_std_pair_std_basic_string_char___int___2_::constructor_2(
            field_ptr!(this, pairs),
            RvalueRef::bind(field_ptr!(_a0, pairs)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(1);
        SV_std_basic_string_char___8_::constructor_1(field_ptr!(this, ext));
        SV_unsigned_int__4_::constructor_1(field_ptr!(this, nums));
        SV_std_pair_std_basic_string_char___int___2_::constructor_1(field_ptr!(this, pairs));
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(432)]
pub struct Parser {
    #[offset(0)]
    #[byte_size(432)]
    ir: IR,
}
impl Parser {
    pub fn parse(this: LvalueRef<Self>, mut s: Ptr<i8>) {
        let this = this.as_pointer();
        let e: Value<Vec<i8>> = Rc::new(RefCell::new({
            let mut __bytes = (s).to_c_bytes();
            __bytes.push(0);
            __bytes
        }));
        let _dtor_e = DestroyGuard::new(&e);
        {
            temporary!(__tmp_0: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(3_u32)));
                SV_unsigned_int__4_::push_back_8(
                    LvalueRef::bind(field_ptr!(field_ptr!(this, ir), nums)),
                    RvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        };
        ({
            SV_std_basic_string_char___8_::push_back_8(
                LvalueRef::bind(field_ptr!(field_ptr!(this, ir), ext)),
                RvalueRef::bind(e.as_pointer()),
            )
        });
        {
            temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"lit")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                SV_std_basic_string_char___8_::push_back_8(
                    LvalueRef::bind(field_ptr!(field_ptr!(this, ir), ext)),
                    RvalueRef::bind(__tmp_1.as_pointer()),
                )
            })
        };
        {
            temporary!(__tmp_2: Value<(Value<Vec<i8>>, Value<i32>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new(
                            ({
                                let mut __bytes = (s).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            })
                        )),
                        Rc::new(RefCell::new((4)))
                    )))
                );
                SV_std_pair_std_basic_string_char___int___2_::push_back_8(
                    LvalueRef::bind(field_ptr!(field_ptr!(this, ir), pairs)),
                    RvalueRef::bind(__tmp_2.as_pointer()),
                )
            })
        };
    }
    pub fn get(this: LvalueRef<Self>) -> LvalueRef<IR> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, ir));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        IR::constructor_1(field_ptr!(this, ir));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Parser>) {
        let _a0 = _a0.as_pointer();
        IR::constructor_3(field_ptr!(this, ir), RvalueRef::bind(field_ptr!(_a0, ir)));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(440)]
pub struct Compiler {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Compiler_VTable>,
    #[offset(8)]
    #[byte_size(432)]
    pub ir: IR,
}
pub struct Compiler_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Compiler>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Compiler>),
    pub __destroy: fn(Ptr<Compiler>),
}
impl Compiler {
    const __VTABLE_0: Compiler_VTable = Compiler_VTable {
        __type: TypeInfo::of::<Compiler>(c"8Compiler"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Compiler>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl Compiler {
    fn delete_virtual(__p: Ptr<Compiler>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Compiler {
    fn destroy_virtual(this: LvalueRef<Compiler>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Compiler {
    pub fn constructor_1(this: Ptr<Self>, i: RvalueRef<IR>) {
        let i = i.as_pointer();
        field!(this, __vptr).write(VPtr::new(&Compiler::__VTABLE_0));
        IR::constructor_3(field_ptr!(this, ir), RvalueRef::bind((i).clone()));
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
#[byte_size(720)]
pub struct GL {
    #[offset(0)]
    #[byte_size(440)]
    pub __base: Compiler,
    #[offset(440)]
    #[byte_size(280)]
    pub more: SV_std_basic_string_char___8_,
}
impl GL {
    const __VTABLE_0: Compiler_VTable = Compiler_VTable {
        __type: TypeInfo::of::<GL>(c"2GL"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<GL>(offset_of_field!(GL, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<GL>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Compiler>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<GL>(offset_of_field!(GL, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<GL>(offset_of_field!(GL, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl GL {
    fn delete_virtual(__p: Ptr<GL>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl GL {
    fn destroy_virtual(this: LvalueRef<GL>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl GL {
    pub fn constructor_1(this: Ptr<Self>, i: RvalueRef<IR>) {
        let i = i.as_pointer();
        Compiler::constructor_1(field_ptr!(this, __base), RvalueRef::bind((i).clone()));
        field!(field!(this, __base), __vptr).write(VPtr::new(&GL::__VTABLE_0));
        SV_std_basic_string_char___8_::constructor_1(field_ptr!(this, more));
        {
            temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"m")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                SV_std_basic_string_char___8_::push_back_8(
                    LvalueRef::bind(field_ptr!(this, more)),
                    RvalueRef::bind(__tmp_3.as_pointer()),
                )
            })
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(p, Parser::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                ({
                    Parser::parse(
                        LvalueRef::bind(p.as_pointer()),
                        Ptr::<i8>::from_string_literal(b"first"),
                    )
                });
            }
            i.prefix_inc();
        }
    }
    {
        let __range1: Ptr<SV_std_basic_string_char___8_> = field_ptr!(
            ({ Parser::get(LvalueRef::bind(p.as_pointer()),) }).as_pointer(),
            ext
        );
        let __begin1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(
            ({ SV_std_basic_string_char___8_::begin(LvalueRef::bind((__range1).clone())) }),
        ));
        let __end1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(
            ({ SV_std_basic_string_char___8_::end(LvalueRef::bind((__range1).clone())) }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<Vec<i8>> = (*__begin1.borrow()).clone();
            printf!(b"%s ", (e.decay()));
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    let mut g: Ptr<GL> = {
        let __p = Ptr::alloc(<GL as ZeroInitialization>::zero_init());
        GL::constructor_1(
            __p.clone(),
            RvalueRef::bind(({ Parser::get(LvalueRef::bind(p.as_pointer())) }).as_pointer()),
        );
        __p
    };
    {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            SV_std_basic_string_char___8_::push_back_8(
                LvalueRef::bind(field_ptr!(field_ptr!(field_ptr!(g, __base), ir), ext)),
                RvalueRef::bind(__tmp_4.as_pointer()),
            )
        })
    };
    {
        let __begin1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(
            ({
                SV_std_basic_string_char___8_::begin(LvalueRef::bind(field_ptr!(
                    field_ptr!(field_ptr!(g, __base), ir),
                    ext
                )))
            }),
        ));
        let __end1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(
            ({
                SV_std_basic_string_char___8_::end(LvalueRef::bind(field_ptr!(
                    field_ptr!(field_ptr!(g, __base), ir),
                    ext
                )))
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<Vec<i8>> = (*__begin1.borrow()).clone();
            printf!(b"%s ", (e.decay()));
        }
    }
    {
        let __begin1: Value<Ptr<(Value<Vec<i8>>, Value<i32>)>> = Rc::new(RefCell::new(
            ({
                SV_std_pair_std_basic_string_char___int___2_::begin(LvalueRef::bind(field_ptr!(
                    field_ptr!(field_ptr!(g, __base), ir),
                    pairs
                )))
            }),
        ));
        let __end1: Value<Ptr<(Value<Vec<i8>>, Value<i32>)>> = Rc::new(RefCell::new(
            ({
                SV_std_pair_std_basic_string_char___int___2_::end(LvalueRef::bind(field_ptr!(
                    field_ptr!(field_ptr!(g, __base), ir),
                    pairs
                )))
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<(Value<Vec<i8>>, Value<i32>)> = (*__begin1.borrow()).clone();
            printf!(
                b"%s%d ",
                ({ (*e.upgrade().deref()).0.decay() }),
                (*(*e.upgrade().deref()).1.borrow())
            );
        }
    }
    printf!(
        b"%zu %zu %s\n",
        ({
            SV_std_basic_string_char___8_::count(LvalueRef::bind(field_ptr!(
                ({ Parser::get(LvalueRef::bind(p.as_pointer()),) }).as_pointer(),
                ext
            )))
        }),
        ({
            SV_unsigned_int__4_::count(LvalueRef::bind(field_ptr!(
                field_ptr!(field_ptr!(g, __base), ir),
                nums
            )))
        }),
        (({ SV_std_basic_string_char___8_::begin(LvalueRef::bind(field_ptr!(g, more)),) }).decay())
    );
    {
        let __p = (g).clone();
        if !__p.is_null() {
            let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
            let __f = __p.with(|__s| __s.__vptr).get().__delete;
            __f(__p);
        }
    };
    object!(q, Parser::constructor_1());
    ({
        Parser::parse(
            LvalueRef::bind(q.as_pointer()),
            Ptr::<i8>::from_string_literal(b"only"),
        )
    });
    object!(
        c,
        Compiler::constructor_1(RvalueRef::bind(
            ({ Parser::get(LvalueRef::bind(q.as_pointer()),) }).as_pointer()
        ))
    );
    {
        let __begin1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(
            ({
                SV_std_basic_string_char___8_::begin(LvalueRef::bind(field_ptr!(
                    field_ptr!(c.as_pointer(), ir),
                    ext
                )))
            }),
        ));
        let __end1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(
            ({
                SV_std_basic_string_char___8_::end(LvalueRef::bind(field_ptr!(
                    field_ptr!(c.as_pointer(), ir),
                    ext
                )))
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<Vec<i8>> = (*__begin1.borrow()).clone();
            printf!(b"%s ", (e.decay()));
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {}
