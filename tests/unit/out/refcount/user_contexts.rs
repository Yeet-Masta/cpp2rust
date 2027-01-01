extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(128)]
pub struct __sigset_t_struct {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(16)]
    pub __val: Box<[u64]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct stack_t {
    #[offset(0)]
    #[byte_size(8)]
    pub ss_sp: AnyPtr,
    #[offset(8)]
    pub ss_flags: i32,
    #[offset(16)]
    pub ss_size: usize,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct _libc_fpxreg {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(4)]
    pub significand: Box<[u16]>,
    #[offset(8)]
    pub exponent: u16,
    #[offset(10)]
    #[byte_size(6)]
    #[array_len(3)]
    pub __glibc_reserved1: Box<[u16]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct _libc_xmmreg {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(4)]
    pub element: Box<[u32]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(512)]
pub struct _libc_fpstate {
    #[offset(0)]
    pub cwd: u16,
    #[offset(2)]
    pub swd: u16,
    #[offset(4)]
    pub ftw: u16,
    #[offset(6)]
    pub fop: u16,
    #[offset(8)]
    pub rip: u64,
    #[offset(16)]
    pub rdp: u64,
    #[offset(24)]
    pub mxcsr: u32,
    #[offset(28)]
    pub mxcr_mask: u32,
    #[offset(32)]
    #[byte_size(128)]
    #[array_len(8)]
    pub _st: Box<[_libc_fpxreg]>,
    #[offset(160)]
    #[byte_size(256)]
    #[array_len(16)]
    pub _xmm: Box<[_libc_xmmreg]>,
    #[offset(416)]
    #[byte_size(96)]
    #[array_len(24)]
    pub __glibc_reserved1: Box<[u32]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(256)]
pub struct mcontext_t_struct {
    #[offset(0)]
    #[byte_size(184)]
    #[array_len(23)]
    pub gregs: Box<[i64]>,
    #[offset(184)]
    #[byte_size(8)]
    pub fpregs: Ptr<_libc_fpstate>,
    #[offset(192)]
    #[byte_size(64)]
    #[array_len(8)]
    pub __reserved1: Box<[u64]>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(976)]
pub struct ucontext_t {
    #[offset(0)]
    pub uc_flags: u64,
    #[offset(8)]
    #[byte_size(8)]
    pub uc_link: Ptr<ucontext_t>,
    #[offset(16)]
    #[byte_size(24)]
    pub uc_stack: stack_t,
    #[offset(40)]
    #[byte_size(256)]
    pub uc_mcontext: mcontext_t_struct,
    #[offset(296)]
    #[byte_size(128)]
    pub uc_sigmask: __sigset_t_struct,
    #[offset(424)]
    #[byte_size(512)]
    pub __fpregs_mem: _libc_fpstate,
    #[offset(936)]
    #[byte_size(32)]
    #[array_len(4)]
    pub __ssp: Box<[u64]>,
    #[offset(968)]
    pub __place: u64,
}
pub fn sigemptyset_0(mut set: Ptr<__sigset_t_struct>) -> i32 {
    {
        let mut i: u32 = 0_u32;
        'loop_: while { i as usize } < {
            (::std::mem::size_of::<[u64; 16]>() as usize)
                .wrapping_div(::std::mem::size_of::<u64>() as usize)
        } {
            'for_body: {
                array_elem!(set, __val, i).write(0_u64);
            }
            i.prefix_inc();
        }
    }
    return 0;
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(56)]
pub struct __cpp2rust_context_start {
    #[offset(0)]
    #[byte_size(8)]
    pub __function: FnPtr<fn()>,
    #[offset(8)]
    pub __count: i32,
    #[offset(12)]
    #[byte_size(32)]
    #[array_len(8)]
    pub __args: Box<[i32]>,
    #[offset(48)]
    #[byte_size(8)]
    pub __link: Ptr<ucontext_t>,
}
pub fn __cpp2rust_run_context_1(mut arg: AnyPtr) -> u64 {
    let start: Value<__cpp2rust_context_start> = Rc::new(RefCell::new(
        (*arg
            .reinterpret_cast::<__cpp2rust_context_start>()
            .upgrade()
            .deref())
        .clone(),
    ));
    libcc2rs::c_free((arg).clone());
    let mut a: Ptr<i32> = array_field_ptr!(start.as_pointer(), __args);
    switch!(match { (*start.borrow()).__count } {
        __v if __v == 0 => {
            {
                { (*start.borrow()).__function.clone() }.call()
            };
            break;
        }
        __v if __v == 1 => {
            {
                ({ (*start.borrow()).__function.clone() }.cast::<fn(i32)>())
                    .call(elem!(a, 0).read())
            };
            break;
        }
        __v if __v == 2 => {
            {
                ({ (*start.borrow()).__function.clone() }.cast::<fn(i32, i32)>())
                    .call(elem!(a, 0).read(), elem!(a, 1).read())
            };
            break;
        }
        __v if __v == 3 => {
            {
                ({ (*start.borrow()).__function.clone() }.cast::<fn(i32, i32, i32)>()).call(
                    elem!(a, 0).read(),
                    elem!(a, 1).read(),
                    elem!(a, 2).read(),
                )
            };
            break;
        }
        __v if __v == 4 => {
            {
                ({ (*start.borrow()).__function.clone() }.cast::<fn(i32, i32, i32, i32)>()).call(
                    elem!(a, 0).read(),
                    elem!(a, 1).read(),
                    elem!(a, 2).read(),
                    elem!(a, 3).read(),
                )
            };
            break;
        }
        __v if __v == 5 => {
            {
                ({ (*start.borrow()).__function.clone() }.cast::<fn(i32, i32, i32, i32, i32)>())
                    .call(
                        elem!(a, 0).read(),
                        elem!(a, 1).read(),
                        elem!(a, 2).read(),
                        elem!(a, 3).read(),
                        elem!(a, 4).read(),
                    )
            };
            break;
        }
        __v if __v == 6 => {
            {
                ({ (*start.borrow()).__function.clone() }
                    .cast::<fn(i32, i32, i32, i32, i32, i32)>())
                .call(
                    elem!(a, 0).read(),
                    elem!(a, 1).read(),
                    elem!(a, 2).read(),
                    elem!(a, 3).read(),
                    elem!(a, 4).read(),
                    elem!(a, 5).read(),
                )
            };
            break;
        }
        __v if __v == 7 => {
            {
                ({ (*start.borrow()).__function.clone() }
                    .cast::<fn(i32, i32, i32, i32, i32, i32, i32)>())
                .call(
                    elem!(a, 0).read(),
                    elem!(a, 1).read(),
                    elem!(a, 2).read(),
                    elem!(a, 3).read(),
                    elem!(a, 4).read(),
                    elem!(a, 5).read(),
                    elem!(a, 6).read(),
                )
            };
            break;
        }
        _ => {
            {
                ({ (*start.borrow()).__function.clone() }
                    .cast::<fn(i32, i32, i32, i32, i32, i32, i32, i32)>())
                .call(
                    elem!(a, 0).read(),
                    elem!(a, 1).read(),
                    elem!(a, 2).read(),
                    elem!(a, 3).read(),
                    elem!(a, 4).read(),
                    elem!(a, 5).read(),
                    elem!(a, 6).read(),
                    elem!(a, 7).read(),
                )
            };
        }
    });
    if !(!({ (*start.borrow()).__link.clone() }).is_null()) {
        libcc2rs::cpp2rust_exit(0);
    }
    return field!({ (*start.borrow()).__link.clone() }, __place).read();
}
pub fn getcontext_2(mut context: Ptr<ucontext_t>) -> i32 {
    let __rhs = libcc2rs::c_save_context((context).to_any());
    field!(context, __place).write(__rhs);
    return 0;
}
pub fn setcontext_3(mut context: Ptr<ucontext_t>) -> i32 {
    return libcc2rs::c_switch_context(
        AnyPtr::default(),
        (context).to_any(),
        Ptr::<u64>::null(),
        field!(context, __place).read(),
    );
}
pub fn swapcontext_4(mut old: Ptr<ucontext_t>, mut context: Ptr<ucontext_t>) -> i32 {
    return libcc2rs::c_switch_context(
        (old).to_any(),
        (context).to_any(),
        field_ptr!(old, __place),
        field!(context, __place).read(),
    );
}
pub fn makecontext_5(
    mut context: Ptr<ucontext_t>,
    mut function: FnPtr<fn()>,
    count: i32,
    __args: Box<[VaArg]>,
) {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let count: Value<i32> = Rc::new(RefCell::new(count));
    let mut start: Ptr<__cpp2rust_context_start> =
        libcc2rs::c_malloc(56usize).reinterpret_cast::<__cpp2rust_context_start>();
    field!(start, __function).write((function).clone());
    field!(start, __count).write({ *count.borrow() });
    field!(start, __link).write(field!(context, uc_link).cloned());
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*args.borrow_mut()) = __args.decay();
    {
        let mut i: i32 = 0;
        'loop_: while (i < (*count.borrow())) && (i < 8) {
            'for_body: {
                array_elem!(start, __args, i).write((*args.borrow_mut()).arg::<i32>());
            }
            i.prefix_inc();
        }
    };
    let __rhs = libcc2rs::c_make_context(
        (context).to_any(),
        FnPtr::<fn(AnyPtr) -> u64>::new(__cpp2rust_run_context_1),
        (start).to_any(),
    );
    field!(context, __place).write(__rhs);
}
libcc2rs::shared_static!(
    pub static main_context_6: Value<ucontext_t> = <Value<ucontext_t>>::default();
);
libcc2rs::shared_static!(
    pub static a_7: Value<ucontext_t> = <Value<ucontext_t>>::default();
);
libcc2rs::shared_static!(
    pub static b_8: Value<ucontext_t> = <Value<ucontext_t>>::default();
);
libcc2rs::shared_static!(
    pub static loop_9: Value<ucontext_t> = <Value<ucontext_t>>::default();
);
libcc2rs::thread_static!(
    pub static local_10: Value<i32> = Rc::new(RefCell::new(5));
);
pub fn first_11() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a1")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    local_10.with(|rc| *rc.borrow_mut() = 6);
    {
        swapcontext_4(a_7.with(|v| v.as_pointer()), b_8.with(|v| v.as_pointer()))
    };
    printf!(b"a2 %d\n", local_10.with(|rc| *rc.borrow()));
    {
        swapcontext_4(a_7.with(|v| v.as_pointer()), b_8.with(|v| v.as_pointer()))
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a3")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn second_12(mut x: i32, mut y: i32) {
    printf!(b"b1 %d %d %d\n", x, y, local_10.with(|rc| *rc.borrow()));
    local_10.with(|rc| *rc.borrow_mut() = 7);
    {
        swapcontext_4(b_8.with(|v| v.as_pointer()), a_7.with(|v| v.as_pointer()))
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"b2")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        setcontext_3(a_7.with(|v| v.as_pointer()))
    };
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1960)]
pub struct gen_ {
    #[offset(0)]
    #[byte_size(976)]
    pub self_: ucontext_t,
    #[offset(976)]
    #[byte_size(976)]
    pub caller: ucontext_t,
    #[offset(1952)]
    pub value: i32,
    #[offset(1956)]
    pub done: i32,
}
pub fn produce_13(mut lo: u32, mut hi: u32) {
    let mut g: Ptr<gen_> = <Ptr<gen_>>::from_int((lo as usize) | ((hi as usize) << 32));
    {
        let mut i: i32 = 0;
        'loop_: while i < 4 {
            'for_body: {
                field!(g, value).write(i * i);
                {
                    swapcontext_4(field_ptr!(g, self_), field_ptr!(g, caller))
                };
            }
            i.prefix_inc();
        }
    }
    field!(g, done).write(1);
}
pub fn make_14() -> Ptr<gen_> {
    let mut g: Ptr<gen_> = libcc2rs::c_calloc(1_usize, 1960usize).reinterpret_cast::<gen_>();
    {
        getcontext_2(field_ptr!(g, self_))
    };
    let __rhs = libcc2rs::c_malloc(65536_usize);
    field!(field!(field!(g, self_), uc_stack), ss_sp).write(__rhs);
    field!(field!(field!(g, self_), uc_stack), ss_size).write(65536_usize);
    field!(field!(g, self_), uc_link).write(field_ptr!(g, caller));
    let mut p: usize = g.to_int();
    {
        makecontext_5(
            field_ptr!(g, self_),
            FnPtr::<fn(u32, u32)>::new(produce_13).cast::<fn()>(),
            2,
            Box::new([(p as u32).into(), ((p >> 32) as u32).into()]),
        )
    };
    return g;
}
pub fn next_15(mut g: Ptr<gen_>) -> i32 {
    {
        swapcontext_4(field_ptr!(g, caller), field_ptr!(g, self_))
    };
    return !(field!(g, done).read() != 0) as i32;
}
pub fn last_16() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"last")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        getcontext_2(a_7.with(|v| v.as_pointer()))
    };
    (*a_7.with(Value::clone).borrow_mut()).uc_stack.ss_sp = (s1_17.with(|v| v.decay())).to_any();
    (*a_7.with(Value::clone).borrow_mut()).uc_stack.ss_size = ::std::mem::size_of::<[i8; 65536]>();
    (*a_7.with(Value::clone).borrow_mut()).uc_link = main_context_6.with(|v| v.as_pointer());
    {
        sigemptyset_0(field_ptr!(a_7.with(|v| v.as_pointer()), uc_sigmask))
    };
    {
        makecontext_5(
            a_7.with(|v| v.as_pointer()),
            FnPtr::<fn()>::new(first_11),
            0,
            Box::new([]),
        )
    };
    {
        getcontext_2(b_8.with(|v| v.as_pointer()))
    };
    (*b_8.with(Value::clone).borrow_mut()).uc_stack.ss_sp = (s2_18.with(|v| v.decay())).to_any();
    (*b_8.with(Value::clone).borrow_mut()).uc_stack.ss_size = ::std::mem::size_of::<[i8; 65536]>();
    (*b_8.with(Value::clone).borrow_mut()).uc_link = Ptr::<ucontext_t>::null();
    {
        makecontext_5(
            b_8.with(|v| v.as_pointer()),
            FnPtr::<fn(i32, i32)>::new(second_12).cast::<fn()>(),
            2,
            Box::new([(3).into(), (-4_i32).into()]),
        )
    };
    printf!(
        b"%d %d\n",
        {
            swapcontext_4(
                main_context_6.with(|v| v.as_pointer()),
                a_7.with(|v| v.as_pointer()),
            )
        },
        local_10.with(|rc| *rc.borrow())
    );
    let mut g: Ptr<gen_> = { make_14() };
    let mut h: Ptr<gen_> = { make_14() };
    {
        next_15((h).clone())
    };
    'loop_: while ({ next_15((g).clone()) }) != 0 {
        printf!(b"%d", field!(g, value).read());
        if ({ next_15((h).clone()) }) != 0 {
            printf!(b" %d", field!(h, value).read());
        }
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    libcc2rs::c_free(field!(field!(field!(g, self_), uc_stack), ss_sp).cloned());
    libcc2rs::c_free((g).to_any());
    {
        getcontext_2(a_7.with(|v| v.as_pointer()))
    };
    (*a_7.with(Value::clone).borrow_mut()).uc_link = Ptr::<ucontext_t>::null();
    (*a_7.with(Value::clone).borrow_mut()).uc_stack.ss_sp = (s1_17.with(|v| v.decay())).to_any();
    (*a_7.with(Value::clone).borrow_mut()).uc_stack.ss_size = ::std::mem::size_of::<[i8; 65536]>();
    {
        makecontext_5(
            a_7.with(|v| v.as_pointer()),
            FnPtr::<fn()>::new(last_16),
            0,
            Box::new([]),
        )
    };
    libcc2rs::c_fflush(libcc2rs::c_stdout());
    {
        setcontext_3(a_7.with(|v| v.as_pointer()))
    };
    0
}
libcc2rs::shared_static!(
    static s1_17: Value<Box<[i8]>> = Rc::new(RefCell::new(
        (0..65536).map(|_| 0_i8).collect::<Box<[i8]>>(),
    ));
);
libcc2rs::shared_static!(
    static s2_18: Value<Box<[i8]>> = Rc::new(RefCell::new(
        (0..65536).map(|_| 0_i8).collect::<Box<[i8]>>(),
    ));
);
pub fn __cpp2rust_init_globals() {
    let _ = main_context_6.with(|_| ());
    let _ = a_7.with(|_| ());
    let _ = b_8.with(|_| ());
    let _ = loop_9.with(|_| ());
}
