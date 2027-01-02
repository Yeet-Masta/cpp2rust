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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Pair {
    pub image_id: i32,
    pub sampler_id: i32,
    pub name: Vec<libc::c_char>,
    pub counts: [i32; 3],
}
impl Pair {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Pair>) {
        let _a0 = _a0.as_ptr() as *mut Pair;
        (&raw mut (*this).image_id).write((*_a0).image_id);
        (&raw mut (*this).sampler_id).write((*_a0).sampler_id);
        (&raw mut (*this).name).write(std::mem::replace(&mut (*_a0).name, vec![0]));
        (&raw mut (*this).counts).write(std::array::from_fn::<_, 3, _>(|__i: usize| {
            (*_a0).counts[__i]
        }));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).image_id).write(0_i32);
        (&raw mut (*this).sampler_id).write(0_i32);
        (&raw mut (*this).name).write(vec![0]);
        (&raw mut (*this).counts).write([0_i32; 3]);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Outer {
    pub pair: Pair,
    pub value: i32,
}
impl Outer {
    pub unsafe fn constructor_1(this: *mut Self) {
        Pair::constructor_1(&raw mut (*this).pair);
        (&raw mut (*this).value).write(0_i32);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_ptr() as *mut Outer;
        Pair::constructor_3(&raw mut (*this).pair, RvalueRef::bind(&mut (*_a0).pair));
        (&raw mut (*this).value).write((*_a0).value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Plain {
    pub first: i32,
    pub value: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<Pair>, |v| {
        temporary!(__tmp_0: [ Pair ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            v,
            ((&mut (CxxInitializerList::new(
                temporary!(
                    __tmp_0 = [
                        Pair {
                            image_id: 1,
                            sampler_id: 2,
                            name: std::slice::from_raw_parts(
                                c"a".as_ptr(),
                                (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                            counts: [1, 2, 3,],
                        },
                        Pair {
                            image_id: 3,
                            sampler_id: 4,
                            name: std::slice::from_raw_parts(
                                c"b".as_ptr(),
                                (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                            counts: [4, 5, 6,],
                        },
                        Pair {
                            image_id: 3,
                            sampler_id: 5,
                            name: std::slice::from_raw_parts(
                                c"c".as_ptr(),
                                (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                            counts: [7, 8, 9,],
                        },
                    ]
                ) as *const Pair,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    let mut image_id: i32 = 3;
    let mut sampler_id: i32 = 5;
    let mut name: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"d".as_ptr(),
        (0..).take_while(|&i| *(c"d".as_ptr()).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_name = DestroyGuard::new(&raw mut name);
    let mut counts: i32 = 1;
    let mut value: i32 = 7;
    let mut pair: Outer = Outer {
        pair: Pair {
            image_id: 9,
            sampler_id: 8,
            name: std::slice::from_raw_parts(
                c"z".as_ptr(),
                (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
            counts: [1, 1, 1],
        },
        value: 4,
    };
    let _dtor_pair = DestroyGuard::new(&raw mut pair);
    object!(it, RandomAccessIterator<Pair>, |it| {
        temporary!(__tmp_1: RandomAccessIterator<Pair> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<Pair> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_1 = (v).begin());
            temporary!(__tmp_2 = (v).end());
            find_if_1(
                it,
                ParameterObject::bind(&mut __tmp_1),
                ParameterObject::bind(&mut __tmp_2),
                lambda!(
                    {
                        let image_id: i32 = image_id;
                        let sampler_id: i32 = sampler_id;
                    },
                    |p: LvalueRef<Const<Pair>>| -> bool {
                        let p = p.as_ptr() as *const Pair;
                        return (((*p).image_id) == (image_id))
                            && (((*p).sampler_id) == (sampler_id));
                    }
                ),
            )
        }
    });
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        ((*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()).name).as_ptr(),
    );
    let mut set: FnPtr<fn(LvalueRef<Pair>, LvalueRef<Outer>) -> usize> = lambda!(
        {
            let image_id: *mut i32 = &mut image_id;
            let name: *mut Vec<libc::c_char> = &mut name;
            let counts: *mut i32 = &mut counts;
            let value: *mut i32 = &mut value;
            let pair: *mut Outer = &mut pair;
            let sampler_id: *mut i32 = &mut sampler_id;
        },
        |p: LvalueRef<Pair>, o: LvalueRef<Outer>| -> usize {
            let p = p.as_ptr() as *mut Pair;
            let o = o.as_ptr() as *mut Outer;
            (*p).image_id = (*image_id).postfix_inc();
            {
                temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*p).name = std::mem::replace(
                        &mut (*(temporary!(
                            __tmp_3 = {
                                let mut __s = (*name).clone();
                                __s.append_chars(((*p).name).chars());
                                __s
                            }
                        ))),
                        vec![0],
                    );
                }
            };
            (*p).counts[(*counts) as usize] = *counts;
            (*o).value += *value;
            (*o).pair.image_id += (*pair).pair.image_id;
            let mut q: *mut i32 = &mut (*p).sampler_id as *mut i32;
            (*q) += *sampler_id;
            (*image_id) += (*pair).value;
            return ((::std::mem::offset_of!(Plain, value)) as usize)
                .wrapping_add((*value) as usize);
        }
    );
    let mut o: Outer = Outer {
        pair: Pair {
            image_id: 0,
            sampler_id: 0,
            name: std::slice::from_raw_parts(
                c"".as_ptr(),
                (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
            counts: [0, 0, 0],
        },
        value: 0,
    };
    let _dtor_o = DestroyGuard::new(&raw mut o);
    libc::printf(
        c"%zu %zu\n".as_ptr() as *const libc::c_char,
        set.call(
            LvalueRef::bind(&mut (*(v).element(0_usize))),
            LvalueRef::bind(&mut o),
        ),
        set.call(
            LvalueRef::bind(
                &mut (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                    as *mut Pair)),
            ),
            LvalueRef::bind(&mut o),
        ),
    );
    let mut nested: FnPtr<fn() -> i32> = lambda!(
        {
            let value: i32 = value;
            let name: *mut Vec<libc::c_char> = &mut name;
            let o: *mut Outer = &mut o;
        },
        || -> i32 {
            return lambda!(
                {
                    let value: i32 = value;
                    let name: *mut Vec<libc::c_char> = name;
                },
                |mut o: *mut Outer| -> i32 {
                    (*o).value = value;
                    {
                        ((*o).pair.name).append_chars((*name).chars());
                    };
                    return lambda!(
                        {
                            let o: *mut Outer = o;
                            let value: i32 = value;
                        },
                        || -> i32 {
                            return ((*o).value) + (value);
                        }
                    )
                    .call();
                }
            )
            .call(o);
        }
    );
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, nested.call());
    {
        let mut __begin1: RandomAccessIterator<Pair> = (v).begin();
        let mut __end1: RandomAccessIterator<Pair> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut Pair =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Pair));
            libc::printf(
                c"%d %d %s %d\n".as_ptr() as *const libc::c_char,
                (*p).image_id,
                (*p).sampler_id,
                ((*p).name).as_ptr(),
                (*p).counts[(1) as usize],
            );
        }
    }
    libc::printf(
        c"%d %d %s %d %s\n".as_ptr() as *const libc::c_char,
        o.pair.image_id,
        o.value,
        (o.pair.name).as_ptr(),
        image_id,
        (name).as_ptr(),
    );
    0
}
pub unsafe fn find_if_1(
    __return: *mut RandomAccessIterator<Pair>,
    first: ParameterObject<RandomAccessIterator<Pair>>,
    last: ParameterObject<RandomAccessIterator<Pair>>,
    mut pred: FnPtr<fn(LvalueRef<Const<Pair>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Pair>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Pair>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(pred.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut Pair)),
    )))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<Pair>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Pair {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Pair>;
    return <CxxAllocator<Pair> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<Pair>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Pair>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Pair>() as u64) as usize;
}
pub unsafe fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<Pair>>,
    mut object: *mut Pair,
    args: LvalueRef<Const<Pair>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Pair>;
    let args = args.as_ptr() as *const Pair;
    {
        let __p: *mut Pair = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<Pair>>,
    mut object: *mut Pair,
    args: RvalueRef<Pair>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Pair>;
    let args = args.as_ptr() as *mut Pair;
    {
        let __p: *mut Pair = (object as *mut ::libc::c_void).cast();
        Pair::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<Pair>>, mut object: *mut Pair) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Pair>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Pair {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Pair::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
