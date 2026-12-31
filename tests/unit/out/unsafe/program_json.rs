#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type jtype_enum = u32;
pub const jtype_enum_J_NULL: jtype_enum = 0;
pub const jtype_enum_J_BOOL: jtype_enum = 1;
pub const jtype_enum_J_NUM: jtype_enum = 2;
pub const jtype_enum_J_STR: jtype_enum = 3;
pub const jtype_enum_J_ARR: jtype_enum = 4;
pub const jtype_enum_J_OBJ: jtype_enum = 5;
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_1 {
    pub items: *mut *mut json,
    pub keys: *mut *mut libc::c_char,
    pub len: usize,
    pub cap: usize,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_0 {
    pub b: bool,
    pub n: f64,
    pub s: *mut libc::c_char,
    pub c: anon_1,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct json {
    pub type_: jtype_enum,
    pub u: anon_0,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct parser_struct {
    pub p: *const libc::c_char,
    pub err: [libc::c_char; 64],
    pub depth: i32,
}
pub unsafe fn fail_2(
    mut ps: *mut parser_struct,
    mut fmt: *const libc::c_char,
    __args: Box<[VaArg]>,
) -> *mut json {
    let mut ap: *const VaArg = ::std::ptr::null();
    ap = __args.as_ptr();
    if !((*ps).err[(0) as usize] != 0) {
        libcc2rs::unsafe_va::vsnprintf(
            ((*ps).err.as_mut_ptr()),
            (::std::mem::size_of::<[libc::c_char; 64]>()),
            (fmt),
            (ap),
        );
    };
    return std::ptr::null_mut();
}
pub unsafe fn mk_3(mut t: jtype_enum) -> *mut json {
    let mut j: *mut json = (c_calloc((1_usize), (::std::mem::size_of::<json>())) as *mut json);
    if !(!(j).is_null()) {
        std::process::abort();
    }
    (*j).type_ = t;
    return j;
}
pub unsafe fn ws_4(mut p: *mut parser_struct) {
    'loop_: while ((((*(*p).p) as i32) != 0)
        && (libcc2rs::ctype::isspace((((*(*p).p) as u8) as i32)) != 0))
    {
        (*p).p.postfix_inc();
    }
}
pub unsafe fn jfree_5(mut j: *mut json) {
    if !(!(j).is_null()) {
        return;
    }
    'switch: {
        match { ((*j).type_ as u32) } {
            __v if __v == ((jtype_enum_J_STR as i32) as u32) => {
                c_free(((*j).u.s as *mut ::libc::c_void));
                break 'switch;
            }
            __v if __v == ((jtype_enum_J_ARR as i32) as u32)
                || __v == ((jtype_enum_J_OBJ as i32) as u32) =>
            {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while ((i) < ((*j).u.c.len)) {
                        'for_body: {
                            jfree_5((*(*j).u.c.items.offset((i) as isize)));
                            if !((*j).u.c.keys).is_null() {
                                c_free(
                                    ((*(*j).u.c.keys.offset((i) as isize)) as *mut ::libc::c_void),
                                );
                            }
                        }
                        i.postfix_inc();
                    }
                }
                c_free(((*j).u.c.items as *mut ::libc::c_void));
                c_free(((*j).u.c.keys as *mut ::libc::c_void));
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    c_free((j as *mut ::libc::c_void));
}
pub unsafe fn push_6(mut c: *mut json, mut k: *mut libc::c_char, mut v: *mut json) {
    if (((*c).u.c.len) == ((*c).u.c.cap)) {
        (*c).u.c.cap = if ((*c).u.c.cap != 0) {
            ((*c).u.c.cap).wrapping_mul(2_usize)
        } else {
            2_usize
        };
        (*c).u.c.items = (c_realloc(
            ((*c).u.c.items as *mut ::libc::c_void),
            (((*c).u.c.cap as u64).wrapping_mul((::std::mem::size_of::<*mut json>() as u64))
                as usize),
        ) as *mut *mut json);
        if (((*c).type_ as u32) == ((jtype_enum_J_OBJ as i32) as u32)) {
            (*c).u.c.keys = (c_realloc(
                ((*c).u.c.keys as *mut ::libc::c_void),
                (((*c).u.c.cap as u64)
                    .wrapping_mul((::std::mem::size_of::<*mut libc::c_char>() as u64))
                    as usize),
            ) as *mut *mut libc::c_char);
        }
    }
    if !(k).is_null() {
        (*(*c).u.c.keys.offset(((*c).u.c.len) as isize)) = k;
    }
    (*(*c).u.c.items.offset(((*c).u.c.len.postfix_inc()) as isize)) = v;
}
pub unsafe fn str_7(mut p: *mut parser_struct) -> *mut libc::c_char {
    if (((*(*p).p) as i32) != ('\"' as i32)) {
        fail_2(
            p,
            (c"expected string near \'%.5s\'".as_ptr().cast_mut()).cast_const(),
            Box::new([((*p).p).into()]),
        );
        return std::ptr::null_mut();
    }
    let mut s: *const libc::c_char = (*(*p).p.prefix_inc());
    let mut n: usize = 0_usize;
    'loop_: while ((((*(*p).p) as i32) != 0) && (((*(*p).p) as i32) != ('\"' as i32))) {
        if (((*(*p).p) as i32) == ('\\' as i32)) {
            (*p).p.postfix_inc();
        }
        (*p).p.postfix_inc();
        n.postfix_inc();
    }
    let mut out: *mut libc::c_char = (c_malloc(((n).wrapping_add(1_usize))) as *mut libc::c_char);
    let mut w: *mut libc::c_char = out;
    'loop_: while ((s) < ((*p).p)) {
        'for_body: {
            if (((*s) as i32) == ('\\' as i32)) {
                switch!(match ((*(*s.prefix_inc())) as i32) {
                    __v if __v == ('n' as i32) => {
                        (*w.postfix_inc()) = (('\n' as i32) as libc::c_char);
                        break;
                    }
                    __v if __v == ('t' as i32) => {
                        (*w.postfix_inc()) = (('\t' as i32) as libc::c_char);
                        break;
                    }
                    _ => {
                        (*w.postfix_inc()) = (*s);
                    }
                });
            } else {
                (*w.postfix_inc()) = (*s);
            }
        }
        s.postfix_inc();
    }
    (*w) = (0 as libc::c_char);
    (*p).p.postfix_inc();
    return out;
}
pub unsafe fn value_8(mut p: *mut parser_struct) -> *mut json {
    let mut j: *mut json = std::ptr::null_mut();
    let mut c: libc::c_char = (0 as libc::c_char);
    goto_block!({
        '__entry: {
            ws_4(p);
            if ((*(*p).depth.prefix_inc()) > (16)) {
                return fail_2(
                    p,
                    (c"too deep".as_ptr().cast_mut()).cast_const(),
                    Box::new([]),
                );
            }
            j = std::ptr::null_mut();
            c = (*(*p).p);
            if ((c as i32) == ('\"' as i32)) {
                let mut s: *mut libc::c_char = str_7(p);
                if !(s).is_null() {
                    j = mk_3(jtype_enum_J_STR);
                    (*j).u.s = s;
                }
            } else if (((c as i32) == ('[' as i32)) || ((c as i32) == ('{' as i32))) {
                let mut close: libc::c_char = (if ((c as i32) == ('[' as i32)) {
                    (']' as i32)
                } else {
                    ('}' as i32)
                } as libc::c_char);
                j = mk_3(
                    ((if ((c as i32) == ('[' as i32)) {
                        (jtype_enum_J_ARR as i32)
                    } else {
                        (jtype_enum_J_OBJ as i32)
                    }) as jtype_enum),
                );
                (*p).p.postfix_inc();
                ws_4(p);
                if (((*(*p).p) as i32) == (close as i32)) {
                    (*p).p.postfix_inc();
                } else {
                    'loop_: while true {
                        let mut k: *mut libc::c_char = std::ptr::null_mut();
                        ws_4(p);
                        if ((close as i32) == ('}' as i32)) {
                            k = str_7(p);
                            if !(!(k).is_null()) {
                                goto!('bad);
                            }
                            ws_4(p);
                            if (((*(*p).p.postfix_inc()) as i32) != (':' as i32)) {
                                c_free((k as *mut ::libc::c_void));
                                fail_2(
                                    p,
                                    (c"expected \':\'".as_ptr().cast_mut()).cast_const(),
                                    Box::new([]),
                                );
                                goto!('bad);
                            }
                        }
                        let mut v: *mut json = value_8(p);
                        if !(!(v).is_null()) {
                            c_free((k as *mut ::libc::c_void));
                            goto!('bad);
                        }
                        push_6(j, k, v);
                        ws_4(p);
                        if (((*(*p).p) as i32) == (',' as i32)) {
                            (*p).p.postfix_inc();
                            continue 'loop_;
                        }
                        if (((*(*p).p) as i32) == (close as i32)) {
                            (*p).p.postfix_inc();
                            break;
                        }
                        fail_2(
                            p,
                            (c"expected \',\' or \'%c\'".as_ptr().cast_mut()).cast_const(),
                            Box::new([(close as i32).into()]),
                        );
                        goto!('bad);
                    }
                }
            } else if ((!(libc::strncmp(
                ((*p).p),
                ((c"true".as_ptr().cast_mut()).cast_const()),
                (4_usize),
            ) != 0))
                || (!(libc::strncmp(
                    ((*p).p),
                    ((c"null".as_ptr().cast_mut()).cast_const()),
                    (4_usize),
                ) != 0)))
            {
                j = mk_3(
                    ((if ((c as i32) == ('t' as i32)) {
                        (jtype_enum_J_BOOL as i32)
                    } else {
                        (jtype_enum_J_NULL as i32)
                    }) as jtype_enum),
                );
                (*j).u.b = ((c as i32) == ('t' as i32));
                (*p).p = ((*p).p).wrapping_add((4 as i32) as usize);
            } else if !(libc::strncmp(
                ((*p).p),
                ((c"false".as_ptr().cast_mut()).cast_const()),
                (5_usize),
            ) != 0)
            {
                j = mk_3(jtype_enum_J_BOOL);
                (*p).p = ((*p).p).wrapping_add((5 as i32) as usize);
            } else {
                let mut end: *mut libc::c_char = std::ptr::null_mut();
                let mut d: f64 = libc::strtod(((*p).p), (&mut end as *mut *mut libc::c_char));
                if ((end) == ((*p).p as *mut libc::c_char)) {
                    return fail_2(
                        p,
                        (c"unexpected \'%c\' (%d)".as_ptr().cast_mut()).cast_const(),
                        Box::new([(c as i32).into(), (c as i32).into()]),
                    );
                }
                j = mk_3(jtype_enum_J_NUM);
                (*j).u.n = d;
                (*p).p = (end).cast_const();
            }
            (*p).depth.postfix_dec();
            return j;
        }
        'bad: {
            jfree_5(j);
            return std::ptr::null_mut();
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn out_9(mut buf: *mut libc::c_char, mut n: usize, mut j: *const json) -> i32 {
    let mut w: i32 = 0;
    switch!(match ((*j).type_ as u32) {
        __v if __v == ((jtype_enum_J_NULL as i32) as u32) => {
            w += libc::snprintf(
                if !(buf).is_null() {
                    buf.offset((w) as isize)
                } else {
                    std::ptr::null_mut()
                } as *mut libc::c_char,
                if !(buf).is_null() {
                    (n).wrapping_sub((w as usize))
                } else {
                    0_usize
                } as usize,
                (c"null".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            );
            break;
        }
        __v if __v == ((jtype_enum_J_BOOL as i32) as u32) => {
            w += libc::snprintf(
                if !(buf).is_null() {
                    buf.offset((w) as isize)
                } else {
                    std::ptr::null_mut()
                } as *mut libc::c_char,
                if !(buf).is_null() {
                    (n).wrapping_sub((w as usize))
                } else {
                    0_usize
                } as usize,
                (c"%s".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (if (((*j).u.b as i32) != 0) {
                    c"true".as_ptr().cast_mut()
                } else {
                    c"false".as_ptr().cast_mut()
                }),
            );
            break;
        }
        __v if __v == ((jtype_enum_J_NUM as i32) as u32) => {
            w += libc::snprintf(
                if !(buf).is_null() {
                    buf.offset((w) as isize)
                } else {
                    std::ptr::null_mut()
                } as *mut libc::c_char,
                if !(buf).is_null() {
                    (n).wrapping_sub((w as usize))
                } else {
                    0_usize
                } as usize,
                (c"%g".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ((*j).u.n),
            );
            break;
        }
        __v if __v == ((jtype_enum_J_STR as i32) as u32) => {
            w += libc::snprintf(
                if !(buf).is_null() {
                    buf.offset((w) as isize)
                } else {
                    std::ptr::null_mut()
                } as *mut libc::c_char,
                if !(buf).is_null() {
                    (n).wrapping_sub((w as usize))
                } else {
                    0_usize
                } as usize,
                (c"\"%s\"".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                ((*j).u.s),
            );
            break;
        }
        _ => {
            w += libc::snprintf(
                if !(buf).is_null() {
                    buf.offset((w) as isize)
                } else {
                    std::ptr::null_mut()
                } as *mut libc::c_char,
                if !(buf).is_null() {
                    (n).wrapping_sub((w as usize))
                } else {
                    0_usize
                } as usize,
                (c"%c".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (if (((*j).type_ as u32) == ((jtype_enum_J_ARR as i32) as u32)) {
                    ('[' as i32)
                } else {
                    ('{' as i32)
                }),
            );
            {
                let mut i: usize = 0_usize;
                'loop_: while ((i) < ((*j).u.c.len)) {
                    'for_body: {
                        if (i != 0) {
                            w += libc::snprintf(
                                if !(buf).is_null() {
                                    buf.offset((w) as isize)
                                } else {
                                    std::ptr::null_mut()
                                } as *mut libc::c_char,
                                if !(buf).is_null() {
                                    (n).wrapping_sub((w as usize))
                                } else {
                                    0_usize
                                } as usize,
                                (c",".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                            );
                        }
                        if (((*j).type_ as u32) == ((jtype_enum_J_OBJ as i32) as u32)) {
                            w += libc::snprintf(
                                if !(buf).is_null() {
                                    buf.offset((w) as isize)
                                } else {
                                    std::ptr::null_mut()
                                } as *mut libc::c_char,
                                if !(buf).is_null() {
                                    (n).wrapping_sub((w as usize))
                                } else {
                                    0_usize
                                } as usize,
                                (c"\"%s\":".as_ptr().cast_mut()).cast_const()
                                    as *const libc::c_char,
                                (*(*j).u.c.keys.offset((i) as isize)),
                            );
                        }
                        w += ({
                            let _buf: *mut libc::c_char = if !(buf).is_null() {
                                buf.offset((w) as isize)
                            } else {
                                std::ptr::null_mut()
                            };
                            let _n: usize = if !(buf).is_null() {
                                (n).wrapping_sub((w as usize))
                            } else {
                                0_usize
                            };
                            out_9(
                                _buf,
                                _n,
                                (*(*j).u.c.items.offset((i) as isize)).cast_const(),
                            )
                        });
                    }
                    i.postfix_inc();
                }
            }
            w += libc::snprintf(
                if !(buf).is_null() {
                    buf.offset((w) as isize)
                } else {
                    std::ptr::null_mut()
                } as *mut libc::c_char,
                if !(buf).is_null() {
                    (n).wrapping_sub((w as usize))
                } else {
                    0_usize
                } as usize,
                (c"%c".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                (if (((*j).type_ as u32) == ((jtype_enum_J_ARR as i32) as u32)) {
                    (']' as i32)
                } else {
                    ('}' as i32)
                }),
            );
        }
    });
    return w;
}
pub unsafe fn cmp_10(mut a: *const ::libc::c_void, mut b: *const ::libc::c_void) -> i32 {
    let mut x: *const *const json = (a as *const *const json);
    let mut y: *const *const json = (b as *const *const json);
    let mut d: f64 = (((*(*x)).u.n) - ((*(*y)).u.n));
    return ((((d) > (0_f64)) as i32) - (((d) < (0_f64)) as i32));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut tests: [*const libc::c_char; 7] = [
        (c"{\"a\": [3, 1.5, -2e2], \"b\": {\"c\": null, \"d\": true}, \"e\": \"x\\ty\"}"
            .as_ptr()
            .cast_mut())
        .cast_const(),
        (c"[]".as_ptr().cast_mut()).cast_const(),
        (c"[1, 2".as_ptr().cast_mut()).cast_const(),
        (c"{\"k\" 1}".as_ptr().cast_mut()).cast_const(),
        (c"?".as_ptr().cast_mut()).cast_const(),
        (c"[[[[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]]]".as_ptr().cast_mut()).cast_const(),
        (c"[false,{}]".as_ptr().cast_mut()).cast_const(),
    ];
    {
        let mut i: usize = 0_usize;
        'loop_: while ((i)
            < ((::std::mem::size_of::<[*const libc::c_char; 7]>() as usize)
                .wrapping_div((::std::mem::size_of::<*const libc::c_char>() as usize))))
        {
            'for_body: {
                let mut p: parser_struct = parser_struct {
                    p: tests[(i)],
                    err: [0; 64],
                    depth: 0_i32,
                };
                let mut j: *mut json = value_8((&mut p as *mut parser_struct));
                if !(!(j).is_null()) {
                    libc::printf(
                        (c"error: %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                        (p.err.as_mut_ptr()),
                    );
                    break 'for_body;
                }
                if (((*j).type_ as u32) == ((jtype_enum_J_OBJ as i32) as u32)) {
                    libc::qsort(
                        ((*(*(*j).u.c.items.offset((0) as isize))).u.c.items
                            as *mut ::libc::c_void),
                        ((*(*(*j).u.c.items.offset((0) as isize))).u.c.len),
                        (::std::mem::size_of::<*mut json>()),
                        Some(std::mem::transmute::<
                            *const (),
                            unsafe extern "C" fn(
                                *const ::libc::c_void,
                                *const ::libc::c_void,
                            ) -> i32,
                        >(
                            (Some(
                                cmp_10
                                    as unsafe fn(
                                        *const ::libc::c_void,
                                        *const ::libc::c_void,
                                    ) -> i32,
                            ))
                            .expect("ub: null fn pointer call")
                                as *const (),
                        )),
                    );
                }
                let mut n: i32 = out_9(std::ptr::null_mut(), 0_usize, (j).cast_const());
                let mut b: *mut libc::c_char =
                    (c_malloc((((n) + (1)) as usize)) as *mut libc::c_char);
                out_9(b, (((n) + (1)) as usize), (j).cast_const());
                libc::printf(
                    (c"%d %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (n),
                    (b),
                );
                c_free((b as *mut ::libc::c_void));
                jfree_5(j);
            }
            i.postfix_inc();
        }
    }
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
