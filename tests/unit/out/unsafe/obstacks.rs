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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct _obstack_chunk {
    pub limit: *mut libc::c_char,
    pub prev: *mut _obstack_chunk,
    pub contents: [libc::c_char; 4],
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_0 {
    pub tempint: isize,
    pub tempptr: *mut ::libc::c_void,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct obstack {
    pub chunk_size: i64,
    pub chunk: *mut _obstack_chunk,
    pub object_base: *mut libc::c_char,
    pub next_free: *mut libc::c_char,
    pub chunk_limit: *mut libc::c_char,
    pub temp: anon_0,
    pub alignment_mask: i32,
    pub chunkfun: Option<unsafe fn(usize) -> *mut ::libc::c_void>,
    pub chunkfun_with_arg: Option<unsafe fn(*mut ::libc::c_void, usize) -> *mut ::libc::c_void>,
    pub freefun: Option<unsafe fn(*mut ::libc::c_void)>,
    pub freefun_with_arg: Option<unsafe fn(*mut ::libc::c_void, *mut ::libc::c_void)>,
    pub extra_arg: *mut ::libc::c_void,
    __bits0: [u8; 1],
}
pub static mut obstack_alloc_failed_handler_1: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub static mut obstack_exit_failure_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 1 });
pub unsafe fn __cpp2rust_obstack_failed_3() {
    libc::fputs(
        (c"memory exhausted\n".as_ptr().cast_mut()).cast_const(),
        c_stderr(),
    );
    libcc2rs::cpp2rust_exit(*std::cell::LazyCell::force_mut(
        &mut *&raw mut obstack_exit_failure_2,
    ));
}
pub unsafe fn __cpp2rust_obstack_allocate_4(
    mut stack: *mut obstack,
    mut size: usize,
) -> *mut _obstack_chunk {
    let mut chunk: *mut ::libc::c_void = if ((*stack).__bits0.bits::<u32>(0, 1) as i32) != 0 {
        {
            let _arg0: *mut ::libc::c_void = (*stack).extra_arg;
            ((*stack).chunkfun_with_arg).unwrap()(_arg0, size)
        }
    } else {
        ((*stack).chunkfun).unwrap()(size)
    };
    if (chunk).is_null() {
        if !((*std::cell::LazyCell::force_mut(&mut *&raw mut obstack_alloc_failed_handler_1))
            .is_none())
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut obstack_alloc_failed_handler_1))
                .unwrap()();
        }
        __cpp2rust_obstack_failed_3();
    }
    return chunk as *mut _obstack_chunk;
}
pub unsafe fn __cpp2rust_obstack_release_5(
    mut stack: *mut obstack,
    mut chunk: *mut _obstack_chunk,
) {
    if (*stack).__bits0.bits::<u32>(0, 1) != 0 {
        {
            let _arg0: *mut ::libc::c_void = (*stack).extra_arg;
            ((*stack).freefun_with_arg).unwrap()(_arg0, chunk as *mut ::libc::c_void)
        };
    } else {
        ((*stack).freefun).unwrap()(chunk as *mut ::libc::c_void);
    }
}
pub unsafe fn __cpp2rust_obstack_align_6(
    mut chunk: *mut _obstack_chunk,
    mut pointer: *mut libc::c_char,
    mut mask: i32,
) -> *mut libc::c_char {
    let mut base: *mut libc::c_char = chunk as *mut libc::c_char;
    return base.offset(
        (((((pointer as usize).wrapping_sub(base as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            + (mask as i64))
            & (!(mask as isize) as i64)) as isize,
    );
}
pub unsafe fn __cpp2rust_obstack_start_7(
    mut stack: *mut obstack,
    mut size: i32,
    mut alignment: i32,
) -> i32 {
    (*stack).chunk_size = if (size) != (0) { size } else { (4096) - (32) } as i64;
    (*stack).alignment_mask = (if (alignment) != (0) { alignment } else { 16 }) - (1);
    let mut chunk: *mut _obstack_chunk = {
        let _stack: *mut obstack = stack;
        let _size: usize = (*stack).chunk_size as usize;
        __cpp2rust_obstack_allocate_4(_stack, _size)
    };
    (*stack).chunk = chunk;
    (*stack).object_base = {
        let _chunk: *mut _obstack_chunk = chunk;
        let _pointer: *mut libc::c_char = (chunk as *mut libc::c_char)
            .offset((::std::mem::offset_of!(_obstack_chunk, contents)) as isize);
        __cpp2rust_obstack_align_6(_chunk, _pointer, (*stack).alignment_mask)
    };
    (*stack).next_free = (*stack).object_base;
    (*stack).chunk_limit = (chunk as *mut libc::c_char).offset(((*stack).chunk_size) as isize);
    (*chunk).limit = (*stack).chunk_limit;
    (*chunk).prev = std::ptr::null_mut();
    match ({ 0_u32 }, &mut ((*stack).__bits0)) {
        (__tmp_0, __tmp_1) => {
            (*__tmp_1).set_bits::<u32>(1, 1, __tmp_0);
        }
    };
    match ({ 0_u32 }, &mut ((*stack).__bits0)) {
        (__tmp_2, __tmp_3) => {
            (*__tmp_3).set_bits::<u32>(2, 1, __tmp_2);
        }
    };
    return 1;
}
pub unsafe fn _obstack_begin_8(
    mut stack: *mut obstack,
    mut size: i32,
    mut alignment: i32,
    mut allocate: Option<unsafe fn(usize) -> *mut ::libc::c_void>,
    mut release: Option<unsafe fn(*mut ::libc::c_void)>,
) -> i32 {
    ((*stack).chunkfun) = allocate;
    ((*stack).freefun) = release;
    match ({ 0_u32 }, &mut ((*stack).__bits0)) {
        (__tmp_4, __tmp_5) => {
            (*__tmp_5).set_bits::<u32>(0, 1, __tmp_4);
        }
    };
    return __cpp2rust_obstack_start_7(stack, size, alignment);
}
pub unsafe fn _obstack_begin_1_9(
    mut stack: *mut obstack,
    mut size: i32,
    mut alignment: i32,
    mut allocate: Option<unsafe fn(*mut ::libc::c_void, usize) -> *mut ::libc::c_void>,
    mut release: Option<unsafe fn(*mut ::libc::c_void, *mut ::libc::c_void)>,
    mut arg: *mut ::libc::c_void,
) -> i32 {
    ((*stack).chunkfun_with_arg) = allocate;
    ((*stack).freefun_with_arg) = release;
    (*stack).extra_arg = arg;
    match ({ 1_u32 }, &mut ((*stack).__bits0)) {
        (__tmp_6, __tmp_7) => {
            (*__tmp_7).set_bits::<u32>(0, 1, __tmp_6);
        }
    };
    return __cpp2rust_obstack_start_7(stack, size, alignment);
}
pub unsafe fn _obstack_newchunk_10(mut stack: *mut obstack, mut length: i32) {
    let mut old: *mut _obstack_chunk = (*stack).chunk;
    let mut object_size: i64 = (((*stack).next_free as usize)
        .wrapping_sub((*stack).object_base as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed())
        as i64;
    let mut new_size: i64 = ((((object_size) + (length as i64)) + ((object_size) >> (3)))
        + ((*stack).alignment_mask as i64))
        + (100_i64);
    if (new_size) < ((*stack).chunk_size) {
        new_size = (*stack).chunk_size;
    }
    let mut chunk: *mut _obstack_chunk = __cpp2rust_obstack_allocate_4(stack, new_size as usize);
    (*stack).chunk = chunk;
    (*chunk).prev = old;
    (*stack).chunk_limit = (chunk as *mut libc::c_char).offset((new_size) as isize);
    (*chunk).limit = (*stack).chunk_limit;
    let mut base: *mut libc::c_char = {
        let _chunk: *mut _obstack_chunk = chunk;
        let _pointer: *mut libc::c_char = (chunk as *mut libc::c_char)
            .offset((::std::mem::offset_of!(_obstack_chunk, contents)) as isize);
        __cpp2rust_obstack_align_6(_chunk, _pointer, (*stack).alignment_mask)
    };
    {
        let mut __tmp_8 = { base as *mut ::libc::c_void };
        let mut __tmp_9 = { (*stack).object_base as *const ::libc::c_void };
        let mut __tmp_10 = { object_size as usize };
        if (__tmp_10) != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_9, __tmp_8, __tmp_10)
        }
        (__tmp_8)
    };
    if (!((*stack).__bits0.bits::<u32>(1, 1) != 0))
        && (((*stack).object_base)
            == ({
                let _chunk: *mut _obstack_chunk = old;
                let _pointer: *mut libc::c_char = (old as *mut libc::c_char)
                    .offset((::std::mem::offset_of!(_obstack_chunk, contents)) as isize);
                __cpp2rust_obstack_align_6(_chunk, _pointer, (*stack).alignment_mask)
            }))
    {
        (*chunk).prev = (*old).prev;
        __cpp2rust_obstack_release_5(stack, old);
    }
    (*stack).object_base = base;
    (*stack).next_free = base.offset((object_size) as isize);
    match ({ 0_u32 }, &mut ((*stack).__bits0)) {
        (__tmp_11, __tmp_12) => {
            (*__tmp_12).set_bits::<u32>(1, 1, __tmp_11);
        }
    };
}
pub unsafe fn __cpp2rust_obstack_free_11(mut stack: *mut obstack, mut object: *mut ::libc::c_void) {
    let mut chunk: *mut _obstack_chunk = (*stack).chunk;
    'loop_: while (!((chunk).is_null()))
        && (((chunk as *mut ::libc::c_void) >= (object))
            || (((*chunk).limit as *mut ::libc::c_void) < (object)))
    {
        let mut previous: *mut _obstack_chunk = (*chunk).prev;
        __cpp2rust_obstack_release_5(stack, chunk);
        chunk = previous;
        match ({ 1_u32 }, &mut ((*stack).__bits0)) {
            (__tmp_13, __tmp_14) => {
                (*__tmp_14).set_bits::<u32>(1, 1, __tmp_13);
            }
        };
    }
    if !((chunk).is_null()) {
        (*stack).object_base = {
            (*stack).next_free = object as *mut libc::c_char;
            (*stack).next_free
        };
        (*stack).chunk_limit = (*chunk).limit;
        (*stack).chunk = chunk;
    } else if !((object).is_null()) {
        std::process::abort();
    } else {
        (*stack).chunk = std::ptr::null_mut();
    }
}
pub unsafe fn _obstack_memory_used_12(mut stack: *mut obstack) -> i32 {
    let mut size: i32 = 0;
    {
        let mut chunk: *mut _obstack_chunk = (*stack).chunk;
        'loop_: while !((chunk).is_null()) {
            'for_body: {
                size += ((((*chunk).limit as usize)
                    .wrapping_sub((chunk as *mut libc::c_char) as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                    as i64) as i32;
            }
            chunk = (*chunk).prev;
        }
    }
    return size;
}
pub unsafe fn __cpp2rust_obstack_room_13(mut stack: *const obstack) -> i32 {
    return ((((*stack).chunk_limit as usize)
        .wrapping_sub((*stack).next_free as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32;
}
pub unsafe fn __cpp2rust_obstack_make_room_14(mut stack: *mut obstack, mut length: i32) {
    if (__cpp2rust_obstack_room_13((stack).cast_const())) < (length) {
        _obstack_newchunk_10(stack, length);
    }
}
pub unsafe fn __cpp2rust_obstack_blank_15(mut stack: *mut obstack, mut length: i32) {
    if (length) > (0) {
        __cpp2rust_obstack_make_room_14(stack, length);
    }
    (*stack).next_free = ((*stack).next_free).wrapping_add(length as usize);
}
pub unsafe fn __cpp2rust_obstack_grow_16(
    mut stack: *mut obstack,
    mut from: *const ::libc::c_void,
    mut length: i32,
) {
    __cpp2rust_obstack_make_room_14(stack, length);
    {
        let mut __tmp_15 = { (*stack).next_free as *mut ::libc::c_void };
        let mut __tmp_16 = { length as usize };
        if (__tmp_16) != 0 {
            ::std::ptr::copy_nonoverlapping(from, __tmp_15, __tmp_16)
        }
        (__tmp_15)
    };
    (*stack).next_free = ((*stack).next_free).wrapping_add(length as usize);
}
pub unsafe fn __cpp2rust_obstack_1grow_17(mut stack: *mut obstack, mut c: libc::c_char) {
    __cpp2rust_obstack_make_room_14(stack, 1);
    (*(*stack).next_free.postfix_inc()) = c;
}
pub unsafe fn __cpp2rust_obstack_ptr_grow_18(
    mut stack: *mut obstack,
    mut pointer: *const ::libc::c_void,
) {
    __cpp2rust_obstack_make_room_14(stack, ::std::mem::size_of::<*mut ::libc::c_void>() as i32);
    (*((*stack).next_free as *mut *const ::libc::c_void)) = pointer;
    (*stack).next_free = ((*stack).next_free)
        .wrapping_add((::std::mem::size_of::<*mut ::libc::c_void>() as usize) as usize);
}
pub unsafe fn __cpp2rust_obstack_int_grow_19(mut stack: *mut obstack, mut n: i32) {
    __cpp2rust_obstack_make_room_14(stack, ::std::mem::size_of::<i32>() as i32);
    (*((*stack).next_free as *mut i32)) = n;
    (*stack).next_free =
        ((*stack).next_free).wrapping_add((::std::mem::size_of::<i32>() as usize) as usize);
}
pub unsafe fn __cpp2rust_obstack_finish_20(mut stack: *mut obstack) -> *mut ::libc::c_void {
    let mut object: *mut libc::c_char = (*stack).object_base;
    if ((*stack).next_free) == (object) {
        match ({ 1_u32 }, &mut ((*stack).__bits0)) {
            (__tmp_17, __tmp_18) => {
                (*__tmp_18).set_bits::<u32>(1, 1, __tmp_17);
            }
        };
    }
    let mut next: *mut libc::c_char = {
        let _chunk: *mut _obstack_chunk = (*stack).chunk;
        let _pointer: *mut libc::c_char = (*stack).next_free;
        let _mask: i32 = (*stack).alignment_mask;
        __cpp2rust_obstack_align_6(_chunk, _pointer, _mask)
    };
    (*stack).next_free = if (((next as usize)
        .wrapping_sub(((*stack).chunk as *mut libc::c_char) as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        > ((((*stack).chunk_limit as usize)
            .wrapping_sub(((*stack).chunk as *mut libc::c_char) as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
    {
        (*stack).chunk_limit
    } else {
        next
    };
    (*stack).object_base = (*stack).next_free;
    return object as *mut ::libc::c_void;
}
pub unsafe fn __cpp2rust_obstack_alloc_21(
    mut stack: *mut obstack,
    mut length: i32,
) -> *mut ::libc::c_void {
    __cpp2rust_obstack_blank_15(stack, length);
    return __cpp2rust_obstack_finish_20(stack);
}
pub unsafe fn __cpp2rust_obstack_copy_22(
    mut stack: *mut obstack,
    mut from: *const ::libc::c_void,
    mut length: i32,
) -> *mut ::libc::c_void {
    __cpp2rust_obstack_grow_16(stack, from, length);
    return __cpp2rust_obstack_finish_20(stack);
}
pub unsafe fn __cpp2rust_obstack_grow0_23(
    mut stack: *mut obstack,
    mut from: *const ::libc::c_void,
    mut length: i32,
) {
    __cpp2rust_obstack_make_room_14(stack, (length) + (1));
    {
        let mut __tmp_19 = { (*stack).next_free as *mut ::libc::c_void };
        let mut __tmp_20 = { length as usize };
        if (__tmp_20) != 0 {
            ::std::ptr::copy_nonoverlapping(from, __tmp_19, __tmp_20)
        }
        (__tmp_19)
    };
    (*stack).next_free = ((*stack).next_free).wrapping_add(length as usize);
    (*(*stack).next_free.postfix_inc()) = 0 as libc::c_char;
}
pub unsafe fn __cpp2rust_obstack_copy0_24(
    mut stack: *mut obstack,
    mut from: *const ::libc::c_void,
    mut length: i32,
) -> *mut ::libc::c_void {
    __cpp2rust_obstack_grow0_23(stack, from, length);
    return __cpp2rust_obstack_finish_20(stack);
}
pub unsafe fn __cpp2rust_obstack_vprintf_25(
    mut stack: *mut obstack,
    mut format: *const libc::c_char,
    mut args: *const VaArg,
) -> i32 {
    let mut text: *mut libc::c_char = std::ptr::null_mut();
    let mut length: i32 =
        libcc2rs::unsafe_va::vasprintf(&mut text as *mut *mut libc::c_char, format, args);
    if (length) >= (0) {
        __cpp2rust_obstack_grow_16(stack, text as *const ::libc::c_void, length);
        c_free(text as *mut ::libc::c_void);
    }
    return length;
}
pub unsafe fn __cpp2rust_obstack_printf_26(
    mut stack: *mut obstack,
    mut format: *const libc::c_char,
    __args: Box<[VaArg]>,
) -> i32 {
    let mut args: *const VaArg = ::std::ptr::null();
    args = __args.as_ptr();
    let mut length: i32 = __cpp2rust_obstack_vprintf_25(stack, format, args);
    return length;
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct node {
    pub v: i32,
    pub next: *mut node,
}
pub static mut allocated_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub unsafe fn take_28(mut arg: *mut ::libc::c_void, mut n: usize) -> *mut ::libc::c_void {
    (*(arg as *mut i32)).prefix_inc();
    return c_malloc(n);
}
pub unsafe fn give_29(mut arg: *mut ::libc::c_void, mut p: *mut ::libc::c_void) {
    (*(arg as *mut i32)).prefix_dec();
    c_free(p);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut o: obstack = <obstack>::default();
    _obstack_begin_8(
        &mut o as *mut obstack,
        0,
        0,
        std::mem::transmute::<
            Option<unsafe fn(usize) -> *mut ::libc::c_void>,
            Option<unsafe fn(usize) -> *mut ::libc::c_void>,
        >(Some(c_malloc as unsafe fn(usize) -> *mut ::libc::c_void)),
        std::mem::transmute::<
            Option<unsafe fn(*mut ::libc::c_void)>,
            Option<unsafe fn(*mut ::libc::c_void)>,
        >(Some(c_free as unsafe fn(*mut ::libc::c_void))),
    );
    let mut a: *mut libc::c_char = __cpp2rust_obstack_copy0_24(
        &mut o as *mut obstack,
        c"hello".as_ptr().cast_mut() as *const ::libc::c_void,
        5,
    ) as *mut libc::c_char;
    let mut b: *mut libc::c_char = __cpp2rust_obstack_copy_22(
        &mut o as *mut obstack,
        c"world".as_ptr().cast_mut() as *const ::libc::c_void,
        6,
    ) as *mut libc::c_char;
    libc::printf(
        (c"%s %s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        a,
        b,
        (((b as usize).wrapping_sub(a as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (3000) {
            'for_body: {
                __cpp2rust_obstack_1grow_17(
                    &mut o as *mut obstack,
                    (('a' as i32) + ((i) % (26))) as libc::c_char,
                );
            }
            i.prefix_inc();
        }
    }
    __cpp2rust_obstack_grow_16(
        &mut o as *mut obstack,
        c"!".as_ptr().cast_mut() as *const ::libc::c_void,
        1,
    );
    __cpp2rust_obstack_1grow_17(&mut o as *mut obstack, 0 as libc::c_char);
    libc::printf(
        (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((*(&mut o as *mut obstack)).next_free as usize)
            .wrapping_sub((*(&mut o as *mut obstack)).object_base as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as i32,
    );
    let mut big: *mut libc::c_char =
        __cpp2rust_obstack_finish_20(&mut o as *mut obstack) as *mut libc::c_char;
    libc::printf(
        (c"%zu %c\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        libc::strlen((big).cast_const()),
        (*big.offset((2999) as isize)) as i32,
    );
    let mut list: *mut node = std::ptr::null_mut();
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (500) {
            'for_body: {
                let mut n: *mut node = __cpp2rust_obstack_alloc_21(
                    &mut o as *mut obstack,
                    ::std::mem::size_of::<node>() as i32,
                ) as *mut node;
                (*n).v = i;
                (*n).next = list;
                list = n;
            }
            i.prefix_inc();
        }
    }
    let mut sum: i32 = 0;
    {
        let mut n: *mut node = list;
        'loop_: while !(n).is_null() {
            'for_body: {
                sum += (*n).v;
            }
            n = (*n).next;
        }
    }
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        sum,
        _obstack_memory_used_12(&mut o as *mut obstack),
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (2000) {
            'for_body: {
                __cpp2rust_obstack_int_grow_19(&mut o as *mut obstack, i);
            }
            i.prefix_inc();
        }
    }
    let mut numbers: *mut i32 = __cpp2rust_obstack_finish_20(&mut o as *mut obstack) as *mut i32;
    libc::printf(
        (c"%d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *numbers.offset((0) as isize),
        *numbers.offset((1999) as isize),
        (__cpp2rust_obstack_room_13((&raw mut o as *mut obstack).cast_const())) % (16),
    );
    __cpp2rust_obstack_ptr_grow_18(&mut o as *mut obstack, a as *const ::libc::c_void);
    __cpp2rust_obstack_ptr_grow_18(&mut o as *mut obstack, std::ptr::null());
    let mut strings: *mut *mut libc::c_char =
        __cpp2rust_obstack_finish_20(&mut o as *mut obstack) as *mut *mut libc::c_char;
    libc::printf(
        (c"%s %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *strings.offset((0) as isize),
        ((*strings.offset((1) as isize)).is_null()) as i32,
    );
    __cpp2rust_obstack_printf_26(
        &mut o as *mut obstack,
        (c"%d-%s".as_ptr().cast_mut()).cast_const(),
        Box::new([(42).into(), (c"x".as_ptr().cast_mut()).into()]),
    );
    __cpp2rust_obstack_1grow_17(&mut o as *mut obstack, 0 as libc::c_char);
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        __cpp2rust_obstack_finish_20(&mut o as *mut obstack) as *mut libc::c_char,
    );
    __cpp2rust_obstack_blank_15(&mut o as *mut obstack, 10);
    {
        let mut __tmp_21 = { (*(&mut o as *mut obstack)).object_base as *mut ::libc::c_void };
        let byte_0 = (__tmp_21) as *mut u8;
        for offset in 0..(10_usize) {
            *byte_0.offset(offset as isize) = ('z' as i32) as u8;
        }
        (__tmp_21)
    };
    __cpp2rust_obstack_blank_15(&mut o as *mut obstack, -4_i32);
    __cpp2rust_obstack_1grow_17(&mut o as *mut obstack, 0 as libc::c_char);
    libc::printf(
        (c"%s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        __cpp2rust_obstack_finish_20(&mut o as *mut obstack) as *mut libc::c_char,
    );
    __cpp2rust_obstack_free_11(&mut o as *mut obstack, b as *mut ::libc::c_void);
    let mut c: *mut libc::c_char = __cpp2rust_obstack_copy0_24(
        &mut o as *mut obstack,
        c"again".as_ptr().cast_mut() as *const ::libc::c_void,
        5,
    ) as *mut libc::c_char;
    libc::printf(
        (c"%d %s %s\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((c) == (b)) as i32,
        a,
        c,
    );
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((((*(*(&mut o as *mut obstack)).chunk).prev).is_null())
            && (((*(&mut o as *mut obstack)).next_free)
                == ({
                    let _chunk: *mut _obstack_chunk = (*(&mut o as *mut obstack)).chunk;
                    let _pointer: *mut libc::c_char = ((*(&mut o as *mut obstack)).chunk
                        as *mut libc::c_char)
                        .offset((::std::mem::offset_of!(_obstack_chunk, contents)) as isize);
                    let _mask: i32 = (*(&mut o as *mut obstack)).alignment_mask;
                    __cpp2rust_obstack_align_6(_chunk, _pointer, _mask)
                }))) as i32,
    );
    __cpp2rust_obstack_free_11(&mut o as *mut obstack, 0 as *mut ::libc::c_void);
    let mut p: obstack = <obstack>::default();
    _obstack_begin_1_9(
        &mut p as *mut obstack,
        128,
        8,
        std::mem::transmute::<
            Option<unsafe fn(*mut ::libc::c_void, usize) -> *mut ::libc::c_void>,
            Option<unsafe fn(*mut ::libc::c_void, usize) -> *mut ::libc::c_void>,
        >(Some(
            take_28 as unsafe fn(*mut ::libc::c_void, usize) -> *mut ::libc::c_void,
        )),
        std::mem::transmute::<
            Option<unsafe fn(*mut ::libc::c_void, *mut ::libc::c_void)>,
            Option<unsafe fn(*mut ::libc::c_void, *mut ::libc::c_void)>,
        >(Some(
            give_29 as unsafe fn(*mut ::libc::c_void, *mut ::libc::c_void),
        )),
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut allocated_27)) as *mut i32)
            as *mut ::libc::c_void,
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*(&mut p as *mut obstack)).chunk_size) as i32,
        (*(&mut p as *mut obstack)).alignment_mask,
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (50) {
            'for_body: {
                __cpp2rust_obstack_alloc_21(&mut p as *mut obstack, 30);
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut allocated_27),
    );
    __cpp2rust_obstack_free_11(&mut p as *mut obstack, 0 as *mut ::libc::c_void);
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        *std::cell::LazyCell::force_mut(&mut *&raw mut allocated_27),
    );
    0
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const obstack_alloc_failed_handler_1);
    std::cell::LazyCell::force(&*&raw const obstack_exit_failure_2);
    std::cell::LazyCell::force(&*&raw const allocated_27);
}
