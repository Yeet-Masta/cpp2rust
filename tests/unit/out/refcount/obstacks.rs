extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct _obstack_chunk {
    #[offset(0)]
    #[byte_size(8)]
    pub limit: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub prev: Ptr<_obstack_chunk>,
    #[offset(16)]
    #[byte_size(4)]
    #[array_len(4)]
    pub contents: Box<[i8]>,
}
#[derive(VaArg, FnPtrArg, Trivial, Record, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn tempint(this: Ptr<Self>) -> Ptr<isize> {
        this.reinterpret_cast()
    }
    pub fn tempptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(104)]
pub struct obstack {
    #[offset(0)]
    pub chunk_size: i64,
    #[offset(8)]
    #[byte_size(8)]
    pub chunk: Ptr<_obstack_chunk>,
    #[offset(16)]
    #[byte_size(8)]
    pub object_base: Ptr<i8>,
    #[offset(24)]
    #[byte_size(8)]
    pub next_free: Ptr<i8>,
    #[offset(32)]
    #[byte_size(8)]
    pub chunk_limit: Ptr<i8>,
    #[offset(40)]
    #[byte_size(8)]
    pub temp: anon_0,
    #[offset(48)]
    pub alignment_mask: i32,
    #[offset(56)]
    #[byte_size(8)]
    pub chunkfun: FnPtr<fn(usize) -> AnyPtr>,
    #[offset(64)]
    #[byte_size(8)]
    pub chunkfun_with_arg: FnPtr<fn(AnyPtr, usize) -> AnyPtr>,
    #[offset(72)]
    #[byte_size(8)]
    pub freefun: FnPtr<fn(AnyPtr)>,
    #[offset(80)]
    #[byte_size(8)]
    pub freefun_with_arg: FnPtr<fn(AnyPtr, AnyPtr)>,
    #[offset(88)]
    #[byte_size(8)]
    pub extra_arg: AnyPtr,
    #[offset(96)]
    #[bits(768, 1)]
    pub use_extra_arg: u32,
    #[offset(96)]
    #[bits(769, 1)]
    pub maybe_empty_object: u32,
    #[offset(96)]
    #[bits(770, 1)]
    pub alloc_failed: u32,
}
thread_local!(
    pub static obstack_alloc_failed_handler_1: Value<FnPtr<fn()>> =
        Rc::new(RefCell::new(FnPtr::<fn()>::null()));
);
thread_local!(
    pub static obstack_exit_failure_2: Value<i32> = Rc::new(RefCell::new(1));
);
pub fn __cpp2rust_obstack_failed_3() {
    match (Ptr::<i8>::from_string_literal(b"memory exhausted\n"))
        .with_c_bytes(|__bytes| (libcc2rs::c_stderr()).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    libcc2rs::cpp2rust_exit(obstack_exit_failure_2.with(|rc| *rc.borrow()));
}
pub fn __cpp2rust_obstack_allocate_4(
    mut stack: Ptr<obstack>,
    mut size: usize,
) -> Ptr<_obstack_chunk> {
    let mut chunk: AnyPtr = if (field!(stack, use_extra_arg).read() as i32) != 0 {
        {
            field!(stack, chunkfun_with_arg)
                .cloned()
                .call(field!(stack, extra_arg).cloned(), size)
        }
    } else {
        { field!(stack, chunkfun).cloned().call(size) }
    };
    if (chunk).is_null() {
        if !((*obstack_alloc_failed_handler_1.with(Value::clone).borrow()).is_null()) {
            {
                (*obstack_alloc_failed_handler_1.with(Value::clone).borrow()).call()
            };
        }
        ({ __cpp2rust_obstack_failed_3() });
    }
    return chunk.reinterpret_cast::<_obstack_chunk>();
}
pub fn __cpp2rust_obstack_release_5(mut stack: Ptr<obstack>, mut chunk: Ptr<_obstack_chunk>) {
    if field!(stack, use_extra_arg).read() != 0 {
        {
            field!(stack, freefun_with_arg)
                .cloned()
                .call(field!(stack, extra_arg).cloned(), (chunk).to_any())
        };
    } else {
        {
            field!(stack, freefun).cloned().call((chunk).to_any())
        };
    }
}
pub fn __cpp2rust_obstack_align_6(
    mut chunk: Ptr<_obstack_chunk>,
    mut pointer: Ptr<i8>,
    mut mask: i32,
) -> Ptr<i8> {
    let mut base: Ptr<i8> = chunk.reinterpret_cast::<i8>();
    return base.offset(
        ({ ({ (pointer - (base).clone()) as i64 } + { mask as i64 }) } & {
            !(mask as isize) as i64
        }) as isize,
    );
}
pub fn __cpp2rust_obstack_start_7(
    mut stack: Ptr<obstack>,
    mut size: i32,
    mut alignment: i32,
) -> i32 {
    field!(stack, chunk_size).write(if size != 0 { size } else { 4096 - 32 } as i64);
    field!(stack, alignment_mask).write((if alignment != 0 { alignment } else { 16 }) - 1);
    let mut chunk: Ptr<_obstack_chunk> = {
        __cpp2rust_obstack_allocate_4((stack).clone(), field!(stack, chunk_size).read() as usize)
    };
    field!(stack, chunk).write((chunk).clone());
    let __rhs = {
        __cpp2rust_obstack_align_6(
            (chunk).clone(),
            chunk.reinterpret_cast::<i8>().offset((16_usize) as isize),
            field!(stack, alignment_mask).read(),
        )
    };
    field!(stack, object_base).write(__rhs);
    field!(stack, next_free).write(field!(stack, object_base).cloned());
    field!(stack, chunk_limit).write(
        chunk
            .reinterpret_cast::<i8>()
            .offset((field!(stack, chunk_size).read()) as isize),
    );
    field!(chunk, limit).write(field!(stack, chunk_limit).cloned());
    field!(chunk, prev).write(Ptr::<_obstack_chunk>::null());
    {
        match ({ 0_u32 }, &(stack)) {
            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                (*__tmp_1).maybe_empty_object = (__tmp_0) & 0x1;
            }),
        }
    };
    {
        match ({ 0_u32 }, &(stack)) {
            (__tmp_2, __tmp_3) => __tmp_3.with_mut(|__tmp_3| {
                (*__tmp_3).alloc_failed = (__tmp_2) & 0x1;
            }),
        }
    };
    return 1;
}
pub fn _obstack_begin_8(
    mut stack: Ptr<obstack>,
    mut size: i32,
    mut alignment: i32,
    mut allocate: FnPtr<fn(usize) -> AnyPtr>,
    mut release: FnPtr<fn(AnyPtr)>,
) -> i32 {
    field!(stack, chunkfun).write((allocate).clone());
    field!(stack, freefun).write((release).clone());
    {
        match ({ 0_u32 }, &(stack)) {
            (__tmp_4, __tmp_5) => __tmp_5.with_mut(|__tmp_5| {
                (*__tmp_5).use_extra_arg = (__tmp_4) & 0x1;
            }),
        }
    };
    return { __cpp2rust_obstack_start_7(stack, size, alignment) };
}
pub fn _obstack_begin_1_9(
    mut stack: Ptr<obstack>,
    mut size: i32,
    mut alignment: i32,
    mut allocate: FnPtr<fn(AnyPtr, usize) -> AnyPtr>,
    mut release: FnPtr<fn(AnyPtr, AnyPtr)>,
    mut arg: AnyPtr,
) -> i32 {
    field!(stack, chunkfun_with_arg).write((allocate).clone());
    field!(stack, freefun_with_arg).write((release).clone());
    field!(stack, extra_arg).write((arg).clone());
    {
        match ({ 1_u32 }, &(stack)) {
            (__tmp_6, __tmp_7) => __tmp_7.with_mut(|__tmp_7| {
                (*__tmp_7).use_extra_arg = (__tmp_6) & 0x1;
            }),
        }
    };
    return { __cpp2rust_obstack_start_7(stack, size, alignment) };
}
pub fn _obstack_newchunk_10(mut stack: Ptr<obstack>, mut length: i32) {
    let mut old: Ptr<_obstack_chunk> = field!(stack, chunk).cloned();
    let mut object_size: i64 =
        (field!(stack, next_free).cloned() - field!(stack, object_base).cloned()) as i64;
    let mut new_size: i64 = ({ (object_size + (length as i64)) + (object_size >> 3) } + {
        field!(stack, alignment_mask).read() as i64
    }) + 100_i64;
    if { new_size } < { field!(stack, chunk_size).read() } {
        new_size = field!(stack, chunk_size).read();
    }
    let mut chunk: Ptr<_obstack_chunk> =
        { __cpp2rust_obstack_allocate_4((stack).clone(), new_size as usize) };
    field!(stack, chunk).write((chunk).clone());
    field!(chunk, prev).write((old).clone());
    field!(stack, chunk_limit).write(chunk.reinterpret_cast::<i8>().offset((new_size) as isize));
    field!(chunk, limit).write(field!(stack, chunk_limit).cloned());
    let mut base: Ptr<i8> = {
        __cpp2rust_obstack_align_6(
            (chunk).clone(),
            chunk.reinterpret_cast::<i8>().offset((16_usize) as isize),
            field!(stack, alignment_mask).read(),
        )
    };
    {
        let mut __tmp_8 = { (base).to_any() };
        (__tmp_8).memcpy(
            &((field!(stack, object_base).cloned()).to_any()),
            object_size as usize,
        );
        (__tmp_8).clone()
    };
    if (!(field!(stack, maybe_empty_object).read() != 0))
        && ({ field!(stack, object_base).cloned() } == {
            {
                __cpp2rust_obstack_align_6(
                    (old).clone(),
                    old.reinterpret_cast::<i8>().offset((16_usize) as isize),
                    field!(stack, alignment_mask).read(),
                )
            }
        })
    {
        field!(chunk, prev).write(field!(old, prev).cloned());
        {
            __cpp2rust_obstack_release_5((stack).clone(), (old).clone())
        };
    }
    field!(stack, object_base).write((base).clone());
    field!(stack, next_free).write(base.offset((object_size) as isize));
    {
        match ({ 0_u32 }, &(stack)) {
            (__tmp_9, __tmp_10) => __tmp_10.with_mut(|__tmp_10| {
                (*__tmp_10).maybe_empty_object = (__tmp_9) & 0x1;
            }),
        }
    };
}
pub fn __cpp2rust_obstack_free_11(mut stack: Ptr<obstack>, mut object: AnyPtr) {
    let mut chunk: Ptr<_obstack_chunk> = field!(stack, chunk).cloned();
    'loop_: while (!((chunk).is_null()))
        && (({ (chunk).to_any() } >= { (object).clone() })
            || ({ (field!(chunk, limit).cloned()).to_any() } < { (object).clone() }))
    {
        let mut previous: Ptr<_obstack_chunk> = field!(chunk, prev).cloned();
        {
            __cpp2rust_obstack_release_5((stack).clone(), (chunk).clone())
        };
        chunk = (previous).clone();
        {
            match ({ 1_u32 }, &(stack)) {
                (__tmp_11, __tmp_12) => __tmp_12.with_mut(|__tmp_12| {
                    (*__tmp_12).maybe_empty_object = (__tmp_11) & 0x1;
                }),
            }
        };
    }
    if !((chunk).is_null()) {
        let __rhs = {
            field!(stack, next_free).write(object.reinterpret_cast::<i8>());
            field!(stack, next_free).cloned()
        };
        field!(stack, object_base).write(__rhs);
        field!(stack, chunk_limit).write(field!(chunk, limit).cloned());
        field!(stack, chunk).write((chunk).clone());
    } else if !((object).is_null()) {
        std::process::abort();
    } else {
        field!(stack, chunk).write(Ptr::<_obstack_chunk>::null());
    }
}
pub fn _obstack_memory_used_12(mut stack: Ptr<obstack>) -> i32 {
    let mut size: i32 = 0;
    {
        let mut chunk: Ptr<_obstack_chunk> = field!(stack, chunk).cloned();
        'loop_: while !((chunk).is_null()) {
            'for_body: {
                size += ((field!(chunk, limit).cloned() - chunk.reinterpret_cast::<i8>()) as i64)
                    as i32;
            }
            chunk = field!(chunk, prev).cloned();
        }
    }
    return size;
}
pub fn __cpp2rust_obstack_room_13(mut stack: Ptr<obstack>) -> i32 {
    return ((field!(stack, chunk_limit).cloned() - field!(stack, next_free).cloned()) as i64)
        as i32;
}
pub fn __cpp2rust_obstack_make_room_14(mut stack: Ptr<obstack>, mut length: i32) {
    if { { __cpp2rust_obstack_room_13((stack).clone()) } } < { length } {
        {
            _obstack_newchunk_10((stack).clone(), length)
        };
    }
}
pub fn __cpp2rust_obstack_blank_15(mut stack: Ptr<obstack>, mut length: i32) {
    if length > 0 {
        {
            __cpp2rust_obstack_make_room_14((stack).clone(), length)
        };
    }
    {
        let _ptr = field!(stack, next_free);
        _ptr.write(_ptr.read() + length)
    };
}
pub fn __cpp2rust_obstack_grow_16(mut stack: Ptr<obstack>, mut from: AnyPtr, mut length: i32) {
    {
        __cpp2rust_obstack_make_room_14((stack).clone(), length)
    };
    {
        let mut __tmp_13 = { (field!(stack, next_free).cloned()).to_any() };
        (__tmp_13).memcpy(&(from), length as usize);
        (__tmp_13).clone()
    };
    {
        let _ptr = field!(stack, next_free);
        _ptr.write(_ptr.read() + length)
    };
}
pub fn __cpp2rust_obstack_1grow_17(mut stack: Ptr<obstack>, mut c: i8) {
    {
        __cpp2rust_obstack_make_room_14((stack).clone(), 1)
    };
    let __rhs = c;
    field!(stack, next_free)
        .with_mut(|__v| __v.postfix_inc())
        .write(__rhs);
}
pub fn __cpp2rust_obstack_ptr_grow_18(mut stack: Ptr<obstack>, mut pointer: AnyPtr) {
    {
        __cpp2rust_obstack_make_room_14((stack).clone(), 8usize as i32)
    };
    field!(stack, next_free)
        .cloned()
        .reinterpret_cast::<AnyPtr>()
        .write((pointer).clone());
    {
        let _ptr = field!(stack, next_free);
        _ptr.write(_ptr.read() + 8usize)
    };
}
pub fn __cpp2rust_obstack_int_grow_19(mut stack: Ptr<obstack>, mut n: i32) {
    {
        __cpp2rust_obstack_make_room_14((stack).clone(), ::std::mem::size_of::<i32>() as i32)
    };
    field!(stack, next_free)
        .cloned()
        .reinterpret_cast::<i32>()
        .write(n);
    {
        let _ptr = field!(stack, next_free);
        _ptr.write(_ptr.read() + ::std::mem::size_of::<i32>())
    };
}
pub fn __cpp2rust_obstack_finish_20(mut stack: Ptr<obstack>) -> AnyPtr {
    let mut object: Ptr<i8> = field!(stack, object_base).cloned();
    if { field!(stack, next_free).cloned() } == { (object).clone() } {
        {
            match ({ 1_u32 }, &(stack)) {
                (__tmp_14, __tmp_15) => __tmp_15.with_mut(|__tmp_15| {
                    (*__tmp_15).maybe_empty_object = (__tmp_14) & 0x1;
                }),
            }
        };
    }
    let mut next: Ptr<i8> = {
        __cpp2rust_obstack_align_6(
            field!(stack, chunk).cloned(),
            field!(stack, next_free).cloned(),
            field!(stack, alignment_mask).read(),
        )
    };
    field!(stack, next_free).write(
        if { ((next).clone() - field!(stack, chunk).cloned().reinterpret_cast::<i8>()) as i64 } > {
            (field!(stack, chunk_limit).cloned()
                - field!(stack, chunk).cloned().reinterpret_cast::<i8>()) as i64
        } {
            field!(stack, chunk_limit).cloned()
        } else {
            (next).clone()
        },
    );
    field!(stack, object_base).write(field!(stack, next_free).cloned());
    return (object).to_any();
}
pub fn __cpp2rust_obstack_alloc_21(mut stack: Ptr<obstack>, mut length: i32) -> AnyPtr {
    {
        __cpp2rust_obstack_blank_15((stack).clone(), length)
    };
    return { __cpp2rust_obstack_finish_20(stack) };
}
pub fn __cpp2rust_obstack_copy_22(
    mut stack: Ptr<obstack>,
    mut from: AnyPtr,
    mut length: i32,
) -> AnyPtr {
    {
        __cpp2rust_obstack_grow_16((stack).clone(), (from).clone(), length)
    };
    return { __cpp2rust_obstack_finish_20(stack) };
}
pub fn __cpp2rust_obstack_grow0_23(mut stack: Ptr<obstack>, mut from: AnyPtr, mut length: i32) {
    {
        __cpp2rust_obstack_make_room_14((stack).clone(), length + 1)
    };
    {
        let mut __tmp_16 = { (field!(stack, next_free).cloned()).to_any() };
        (__tmp_16).memcpy(&(from), length as usize);
        (__tmp_16).clone()
    };
    {
        let _ptr = field!(stack, next_free);
        _ptr.write(_ptr.read() + length)
    };
    field!(stack, next_free)
        .with_mut(|__v| __v.postfix_inc())
        .write(0_i8);
}
pub fn __cpp2rust_obstack_copy0_24(
    mut stack: Ptr<obstack>,
    mut from: AnyPtr,
    mut length: i32,
) -> AnyPtr {
    {
        __cpp2rust_obstack_grow0_23((stack).clone(), (from).clone(), length)
    };
    return { __cpp2rust_obstack_finish_20(stack) };
}
pub fn __cpp2rust_obstack_vprintf_25(
    mut stack: Ptr<obstack>,
    mut format: Ptr<i8>,
    args: Ptr<VaArg>,
) -> i32 {
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(args));
    let text: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut length: i32 = {
        let __text =
            (format).with_c_bytes(|__fmt| libcc2rs::format_va(__fmt, { (*args.borrow()).clone() }));
        (text.as_pointer()).write(libcc2rs::c_string(&__text));
        __text.len() as i32
    };
    if length >= 0 {
        {
            __cpp2rust_obstack_grow_16((stack).clone(), { (*text.borrow()).to_any() }, length)
        };
        libcc2rs::c_free({ (*text.borrow()).to_any() });
    }
    return length;
}
pub fn __cpp2rust_obstack_printf_26(
    mut stack: Ptr<obstack>,
    format: Ptr<i8>,
    __args: Box<[VaArg]>,
) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let format: Value<Ptr<i8>> = Rc::new(RefCell::new(format));
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*args.borrow_mut()) = __args.decay();
    let mut length: i32 = {
        __cpp2rust_obstack_vprintf_25((stack).clone(), { (*format.borrow()).clone() }, {
            (*args.borrow()).clone()
        })
    };
    return length;
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct node {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<node>,
}
thread_local!(
    pub static allocated_27: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn take_28(mut arg: AnyPtr, mut n: usize) -> AnyPtr {
    arg.reinterpret_cast::<i32>().with_mut(|__v| {
        __v.prefix_inc();
    });
    return libcc2rs::c_malloc(n);
}
pub fn give_29(mut arg: AnyPtr, mut p: AnyPtr) {
    arg.reinterpret_cast::<i32>().with_mut(|__v| {
        __v.prefix_dec();
    });
    libcc2rs::c_free((p).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let o: Value<obstack> = <Value<obstack>>::default();
    {
        _obstack_begin_8(
            o.as_pointer(),
            0,
            0,
            FnPtr::<fn(usize) -> AnyPtr>::new(c_malloc).cast::<fn(usize) -> AnyPtr>(),
            FnPtr::<fn(AnyPtr)>::new(c_free).cast::<fn(AnyPtr)>(),
        )
    };
    let mut a: Ptr<i8> = ({
        __cpp2rust_obstack_copy0_24(
            o.as_pointer(),
            (Ptr::<i8>::from_string_literal(b"hello")).to_any(),
            5,
        )
    })
    .reinterpret_cast::<i8>();
    let mut b: Ptr<i8> = ({
        __cpp2rust_obstack_copy_22(
            o.as_pointer(),
            (Ptr::<i8>::from_string_literal(b"world")).to_any(),
            6,
        )
    })
    .reinterpret_cast::<i8>();
    printf!(
        b"%s %s %d\n",
        (a).clone(),
        (b).clone(),
        (((b).clone() - (a).clone()) as i64) as i32
    );
    {
        let mut i: i32 = 0;
        'loop_: while i < 3000 {
            'for_body: {
                {
                    __cpp2rust_obstack_1grow_17(o.as_pointer(), (('a' as i32) + (i % 26)) as i8)
                };
            }
            i.prefix_inc();
        }
    }
    ({
        __cpp2rust_obstack_grow_16(
            o.as_pointer(),
            (Ptr::<i8>::from_string_literal(b"!")).to_any(),
            1,
        )
    });
    {
        __cpp2rust_obstack_1grow_17(o.as_pointer(), 0_i8)
    };
    printf!(
        b"%d ",
        ((field!(o.as_pointer(), next_free).cloned() - field!(o.as_pointer(), object_base).cloned())
            as i64) as i32
    );
    let mut big: Ptr<i8> =
        ({ __cpp2rust_obstack_finish_20(o.as_pointer()) }).reinterpret_cast::<i8>();
    printf!(
        b"%zu %c\n",
        (big).to_c_string_iterator().count(),
        (elem!(big, 2999).read()) as i32
    );
    let mut list: Ptr<node> = Ptr::<node>::null();
    {
        let mut i: i32 = 0;
        'loop_: while i < 500 {
            'for_body: {
                let mut n: Ptr<node> =
                    ({ __cpp2rust_obstack_alloc_21(o.as_pointer(), 16usize as i32) })
                        .reinterpret_cast::<node>();
                field!(n, v).write(i);
                field!(n, next).write((list).clone());
                list = (n).clone();
            }
            i.prefix_inc();
        }
    }
    let mut sum: i32 = 0;
    {
        let mut n: Ptr<node> = (list).clone();
        'loop_: while !(n).is_null() {
            'for_body: {
                sum += field!(n, v).read();
            }
            n = field!(n, next).cloned();
        }
    }
    printf!(b"%d %d\n", sum, {
        _obstack_memory_used_12(o.as_pointer())
    });
    {
        let mut i: i32 = 0;
        'loop_: while i < 2000 {
            'for_body: {
                {
                    __cpp2rust_obstack_int_grow_19(o.as_pointer(), i)
                };
            }
            i.prefix_inc();
        }
    }
    let mut numbers: Ptr<i32> =
        ({ __cpp2rust_obstack_finish_20(o.as_pointer()) }).reinterpret_cast::<i32>();
    printf!(
        b"%d %d %d\n",
        elem!(numbers, 0).read(),
        elem!(numbers, 1999).read(),
        ({ __cpp2rust_obstack_room_13(o.as_pointer(),) }) % 16
    );
    {
        __cpp2rust_obstack_ptr_grow_18(o.as_pointer(), (a).to_any())
    };
    {
        __cpp2rust_obstack_ptr_grow_18(o.as_pointer(), AnyPtr::default())
    };
    let mut strings: Ptr<Ptr<i8>> =
        ({ __cpp2rust_obstack_finish_20(o.as_pointer()) }).reinterpret_cast::<Ptr<i8>>();
    printf!(
        b"%s %d\n",
        elem!(strings, 0).read(),
        ((elem!(strings, 1).read()).is_null()) as i32
    );
    {
        __cpp2rust_obstack_printf_26(
            o.as_pointer(),
            Ptr::<i8>::from_string_literal(b"%d-%s"),
            Box::new([(42).into(), (Ptr::<i8>::from_string_literal(b"x")).into()]),
        )
    };
    {
        __cpp2rust_obstack_1grow_17(o.as_pointer(), 0_i8)
    };
    printf!(
        b"%s\n",
        ({ __cpp2rust_obstack_finish_20(o.as_pointer(),) }).reinterpret_cast::<i8>()
    );
    {
        __cpp2rust_obstack_blank_15(o.as_pointer(), 10)
    };
    {
        let mut __tmp_17 = { (field!(o.as_pointer(), object_base).cloned()).to_any() };
        (__tmp_17).memset(('z' as i32) as u8, 10_usize);
        (__tmp_17).clone()
    };
    {
        __cpp2rust_obstack_blank_15(o.as_pointer(), -4_i32)
    };
    {
        __cpp2rust_obstack_1grow_17(o.as_pointer(), 0_i8)
    };
    printf!(
        b"%s\n",
        ({ __cpp2rust_obstack_finish_20(o.as_pointer(),) }).reinterpret_cast::<i8>()
    );
    {
        __cpp2rust_obstack_free_11(o.as_pointer(), (b).to_any())
    };
    let mut c: Ptr<i8> = ({
        __cpp2rust_obstack_copy0_24(
            o.as_pointer(),
            (Ptr::<i8>::from_string_literal(b"again")).to_any(),
            5,
        )
    })
    .reinterpret_cast::<i8>();
    printf!(
        b"%d %s %s\n",
        ({ (c).clone() } == { (b).clone() }) as i32,
        (a).clone(),
        (c).clone()
    );
    printf!(
        b"%d\n",
        (((field!(field!(o.as_pointer(), chunk).cloned(), prev).cloned()).is_null())
            && ({ field!(o.as_pointer(), next_free).cloned() } == {
                {
                    __cpp2rust_obstack_align_6(
                        field!(o.as_pointer(), chunk).cloned(),
                        field!(o.as_pointer(), chunk)
                            .cloned()
                            .reinterpret_cast::<i8>()
                            .offset((16_usize) as isize),
                        field!(o.as_pointer(), alignment_mask).read(),
                    )
                }
            })) as i32
    );
    {
        __cpp2rust_obstack_free_11(o.as_pointer(), AnyPtr::default())
    };
    let p: Value<obstack> = <Value<obstack>>::default();
    {
        _obstack_begin_1_9(
            p.as_pointer(),
            128,
            8,
            (FnPtr::<fn(AnyPtr, usize) -> AnyPtr>::new(take_28))
                .cast::<fn(AnyPtr, usize) -> AnyPtr>(),
            (FnPtr::<fn(AnyPtr, AnyPtr)>::new(give_29)).cast::<fn(AnyPtr, AnyPtr)>(),
            (allocated_27.with(|v| v.as_pointer())).to_any(),
        )
    };
    printf!(
        b"%d %d\n",
        (field!(p.as_pointer(), chunk_size).read()) as i32,
        field!(p.as_pointer(), alignment_mask).read()
    );
    {
        let mut i: i32 = 0;
        'loop_: while i < 50 {
            'for_body: {
                {
                    __cpp2rust_obstack_alloc_21(p.as_pointer(), 30)
                };
            }
            i.prefix_inc();
        }
    }
    printf!(b"%d\n", allocated_27.with(|rc| *rc.borrow()));
    {
        __cpp2rust_obstack_free_11(p.as_pointer(), AnyPtr::default())
    };
    printf!(b"%d\n", allocated_27.with(|rc| *rc.borrow()));
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = obstack_alloc_failed_handler_1.with(|_| ());
    let _ = obstack_exit_failure_2.with(|_| ());
    let _ = allocated_27.with(|_| ());
}
