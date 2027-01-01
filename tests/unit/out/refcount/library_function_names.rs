extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct imaxdiv_t {
    #[offset(0)]
    pub quot: i64,
    #[offset(8)]
    pub rem: i64,
}
pub fn __cpp2rust_imaxdiv_0(mut a: i64, mut b: i64) -> imaxdiv_t {
    let mut result: imaxdiv_t = <imaxdiv_t>::default();
    result.quot = a / b;
    result.rem = a % b;
    return result;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct __mbstate_t_struct {
    #[offset(0)]
    pub __count: i32,
    #[offset(4)]
    pub __value: u32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct __cpp2rust_hash_entry {
    #[offset(0)]
    pub is_used: i32,
    #[offset(8)]
    #[byte_size(16)]
    pub entry: TableEntry,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct hsearch_data {
    #[offset(0)]
    #[byte_size(8)]
    pub table: Ptr<__cpp2rust_hash_entry>,
    #[offset(8)]
    pub size: u32,
    #[offset(12)]
    pub filled: u32,
}
pub fn hcreate_r_1(mut count: usize, mut table: Ptr<hsearch_data>) -> i32 {
    if (table).is_null() {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return 0;
    }
    if !((field!(table, table).cloned()).is_null()) {
        return 0;
    }
    if count < 3_usize {
        count = 3_usize;
    }
    count |= 1_usize;
    'loop_: while true {
        'for_body: {
            let mut divisor: usize = 3_usize;
            'loop_: while ((divisor).wrapping_mul(divisor) <= count)
                && ((count).wrapping_rem(divisor) != 0_usize)
            {
                divisor = { (divisor).wrapping_add(2_usize) };
            }
            if (divisor).wrapping_mul(divisor) > count {
                break 'loop_;
            }
        }
        count = { (count).wrapping_add(2_usize) };
    }
    if count > 4294967295_usize {
        libcc2rs::cpp2rust_errno().write(libc::ENOMEM);
        return 0;
    }
    let __rhs = libcc2rs::c_calloc(count, 24usize).reinterpret_cast::<__cpp2rust_hash_entry>();
    field!(table, table).write(__rhs);
    if (field!(table, table).cloned()).is_null() {
        return 0;
    }
    field!(table, size).write(count as u32);
    field!(table, filled).write(0_u32);
    return 1;
}
pub fn hdestroy_r_2(mut table: Ptr<hsearch_data>) {
    if (table).is_null() {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return;
    }
    libcc2rs::c_free((field!(table, table).cloned()).to_any());
    field!(table, table).write(Ptr::<__cpp2rust_hash_entry>::null());
}
pub fn hsearch_r_3(
    item: TableEntry,
    mut action: u32,
    mut result: Ptr<Ptr<TableEntry>>,
    mut table: Ptr<hsearch_data>,
) -> i32 {
    let item: Value<TableEntry> = Rc::new(RefCell::new(item));
    let mut hash: u32 = 0_u32;
    {
        let mut c: Ptr<i8> = { (*item.borrow()).key.clone() };
        'loop_: while ((c.read()) as i32) != 0 {
            'for_body: {
                hash = ((hash).wrapping_mul(31_u32)).wrapping_add(((c.read()) as u8) as u32);
            }
            c.prefix_inc();
        }
    }
    let mut index: u32 = (hash).wrapping_rem(field!(table, size).read());
    {
        let mut i: u32 = 0_u32;
        'loop_: while { i } < { field!(table, size).read() } {
            'for_body: {
                let mut entry: Ptr<__cpp2rust_hash_entry> =
                    field!(table, table).cloned().offset((index) as isize);
                if !(field!(entry, is_used).read() != 0) {
                    break 'loop_;
                }
                if {
                    let mut __it1 =
                        (field!(field!(entry, entry), key).cloned()).to_c_string_iterator();
                    let mut __it2 = ({ (*item.borrow()).key.clone() }).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0
                {
                    result.write(field_ptr!(entry, entry));
                    return 1;
                }
                index = if { (index).wrapping_add(1_u32) } == { field!(table, size).read() } {
                    0_u32
                } else {
                    (index).wrapping_add(1_u32)
                };
            }
            i.prefix_inc();
        }
    }
    result.write(Ptr::<TableEntry>::null());
    if action != ((1_i32) as u32) {
        libcc2rs::cpp2rust_errno().write(libc::ESRCH);
        return 0;
    }
    if { field!(table, filled).read() } == { field!(table, size).read() } {
        libcc2rs::cpp2rust_errno().write(libc::ENOMEM);
        return 0;
    }
    field!(table, filled).with_mut(|__v| {
        __v.prefix_inc();
    });
    field!(elem!(field!(table, table).cloned(), index), is_used).write(1);
    field!(elem!(field!(table, table).cloned(), index), entry).write({ (*item.borrow()).clone() });
    result.write(field_ptr!(
        field!(table, table).cloned().offset((index) as isize),
        entry
    ));
    return 1;
}
pub fn strptime_l_4(
    mut string: Ptr<i8>,
    mut format: Ptr<i8>,
    mut time: Ptr<libcc2rs::Tm>,
    mut locale: Ptr<CLocale>,
) -> Ptr<i8> {
    let mut old: Ptr<CLocale> = libcc2rs::c_uselocale((locale).clone());
    let mut end: Ptr<i8> = libcc2rs::c_strptime((string).clone(), (format).clone(), (time).clone());
    libcc2rs::c_uselocale((old).clone());
    return end;
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct rlimit {
    #[offset(0)]
    pub rlim_cur: u64,
    #[offset(8)]
    pub rlim_max: u64,
}
pub fn __cpp2rust_blocks_5(mut size: u64) -> i64 {
    return if size == (-1_i32 as u64) {
        9223372036854775807_i64
    } else {
        ((size).wrapping_div(512_u64)) as i64
    };
}
pub fn ulimit_6(command: i32, __args: Box<[VaArg]>) -> i64 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let command: Value<i32> = Rc::new(RefCell::new(command));
    let limit: Value<rlimit> = <Value<rlimit>>::default();
    if (*command.borrow()) == (1_i32) {
        return if ({ getrlimit_foreign(1_u32, limit.as_pointer()) }) != 0 {
            -1_i32 as i64
        } else {
            { __cpp2rust_blocks_5({ (*limit.borrow()).rlim_cur }) }
        };
    }
    if (*command.borrow()) == (4_i32) {
        return libcc2rs::c_sysconf(4_i32);
    }
    if (*command.borrow()) != (2_i32) {
        libcc2rs::cpp2rust_errno().write(libc::EINVAL);
        return -1_i32 as i64;
    }
    let args: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*args.borrow_mut()) = __args.decay();
    let mut blocks: i64 = (*args.borrow_mut()).arg::<i64>();
    (*limit.borrow_mut()).rlim_cur =
        if (blocks as u64) > ((-1_i32 as u64) as u64).wrapping_div(512_u64) {
            -1_i32 as u64
        } else {
            (blocks as u64).wrapping_mul(512_u64)
        };
    (*limit.borrow_mut()).rlim_max = { (*limit.borrow()).rlim_cur };
    return if ({ setrlimit_foreign(1_u32, limit.as_pointer()) }) != 0 {
        -1_i32 as i64
    } else {
        blocks
    };
}
pub fn mbrtowc_7(
    mut to: Ptr<i32>,
    mut from: Ptr<i8>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t_struct>,
) -> usize {
    if (ps).is_null() {
        ps = internal_8.with(|v| v.as_pointer());
    }
    if (from).is_null() {
        to = Ptr::<i32>::null();
        from = Ptr::<i8>::from_string_literal(b"");
        size = 1_usize;
    }
    {
        let mut i: usize = 0_usize;
        'loop_: while i < size {
            'for_body: {
                {
                    let __rhs = { ((elem!(from, i).read()) as u8) as u32 } << {
                        8 * field!(ps, __count).read()
                    };
                    field!(ps, __value).with_mut(|__v| *__v = *__v | __rhs)
                };
                field!(ps, __count).with_mut(|__v| {
                    __v.prefix_inc();
                });
                let mut c: i32 = libcc2rs::c_decode_character(
                    field!(ps, __value).read(),
                    field!(ps, __count).read(),
                );
                if c != -2_i32 {
                    field!(ps, __count).write(0);
                    field!(ps, __value).write(0_u32);
                    if c == -1_i32 {
                        return -1_i32 as usize;
                    }
                    if !((to).is_null()) {
                        to.write(c);
                    }
                    return if c == 0 {
                        0_usize
                    } else {
                        (i).wrapping_add(1_usize)
                    };
                }
            }
            i.prefix_inc();
        }
    }
    return -2_i32 as usize;
}
thread_local!(
    static internal_8: Value<__mbstate_t_struct> = <Value<__mbstate_t_struct>>::default();
);
pub fn wcrtomb_9(mut to: Ptr<i8>, mut c: i32, mut ps: Ptr<__mbstate_t_struct>) -> usize {
    if !((ps).is_null()) {
        field!(ps, __count).write(0);
        field!(ps, __value).write(0_u32);
    }
    if (to).is_null() {
        return 1_usize;
    }
    let mut bytes: i64 = libcc2rs::c_encode_character(c);
    if bytes < 0_i64 {
        return -1_i32 as usize;
    }
    let mut count: usize = (bytes >> 32) as usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while i < count {
            'for_body: {
                elem!(to, i).write(((bytes >> ((8_usize).wrapping_mul(i))) & 255_i64) as i8);
            }
            i.prefix_inc();
        }
    }
    return count;
}
pub fn mbsnrtowcs_10(
    mut to: Ptr<i32>,
    mut from: Ptr<Ptr<i8>>,
    mut bytes: usize,
    mut size: usize,
    mut ps: Ptr<__mbstate_t_struct>,
) -> usize {
    if (ps).is_null() {
        ps = internal_11.with(|v| v.as_pointer());
    }
    let state: Value<__mbstate_t_struct> = Rc::new(RefCell::new(*ps.upgrade().deref()));
    let mut next: Ptr<i8> = from.read();
    let mut count: usize = 0_usize;
    'loop_: while ((to).is_null()) || (count < size) {
        let c: Value<i32> = Rc::new(RefCell::new(0));
        let mut length: usize =
            { mbrtowc_7(c.as_pointer(), (next).clone(), bytes, state.as_pointer()) };
        if length == (-1_i32 as usize) {
            if !((to).is_null()) {
                from.write((next).clone());
            }
            return -1_i32 as usize;
        }
        if length == (-2_i32 as usize) {
            next += bytes;
            break;
        }
        if !((to).is_null()) {
            elem!(to, count).write({ *c.borrow() });
        }
        if length == 0_usize {
            next = Ptr::<i8>::null();
            break;
        }
        next += length;
        bytes = { (bytes).wrapping_sub(length) };
        count.prefix_inc();
    }
    if !((to).is_null()) {
        from.write((next).clone());
        ps.write({ *state.borrow() });
    }
    return count;
}
thread_local!(
    static internal_11: Value<__mbstate_t_struct> = <Value<__mbstate_t_struct>>::default();
);
pub fn mbsrtowcs_12(
    mut to: Ptr<i32>,
    mut from: Ptr<Ptr<i8>>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t_struct>,
) -> usize {
    return {
        mbsnrtowcs_10(
            to,
            (from).clone(),
            ((from.read()).to_c_string_iterator().count()).wrapping_add(1_usize),
            size,
            if (ps).is_null() {
                internal_13.with(|v| v.as_pointer())
            } else {
                (ps).clone()
            },
        )
    };
}
thread_local!(
    static internal_13: Value<__mbstate_t_struct> = <Value<__mbstate_t_struct>>::default();
);
pub fn wcsnrtombs_14(
    mut to: Ptr<i8>,
    mut from: Ptr<Ptr<i32>>,
    mut characters: usize,
    mut size: usize,
    mut ps: Ptr<__mbstate_t_struct>,
) -> usize {
    let mut next: Ptr<i32> = from.read();
    let mut count: usize = 0_usize;
    'loop_: while characters > 0_usize {
        let bytes: Value<Box<[i8]>> =
            Rc::new(RefCell::new((0..8).map(|_| 0_i8).collect::<Box<[i8]>>()));
        let mut length: usize = { wcrtomb_9(bytes.decay(), next.read(), (ps).clone()) };
        if length == (-1_i32 as usize) {
            if !((to).is_null()) {
                from.write((next).clone());
            }
            return -1_i32 as usize;
        }
        if !((to).is_null()) {
            if (count).wrapping_add(length) > size {
                break;
            }
            {
                let mut __tmp_0 = { (to.offset((count) as isize)).to_any() };
                (__tmp_0).memcpy(&((bytes.decay()).to_any()), length);
                (__tmp_0).clone()
            };
        }
        if (next.read()) == (0 as i32) {
            next = Ptr::<i32>::null();
            break;
        }
        count = { (count).wrapping_add(length) };
        next.prefix_inc();
        characters.prefix_dec();
    }
    if !((to).is_null()) {
        from.write((next).clone());
    }
    return count;
}
pub fn wcsrtombs_15(
    mut to: Ptr<i8>,
    mut from: Ptr<Ptr<i32>>,
    mut size: usize,
    mut ps: Ptr<__mbstate_t_struct>,
) -> usize {
    return { wcsnrtombs_14(to, from, -1_i32 as usize, size, ps) };
}
pub fn wcschrnul_16(mut string: Ptr<i32>, mut c: i32) -> Ptr<i32> {
    'loop_: while ((string.read()) != 0) && ({ string.read() } != { c }) {
        string.prefix_inc();
    }
    return string.reinterpret_cast::<i32>();
}
pub fn wcstol_l_17(
    mut string: Ptr<i32>,
    mut end: Ptr<Ptr<i32>>,
    mut base: i32,
    mut locale: Ptr<CLocale>,
) -> i64 {
    let mut old: Ptr<CLocale> = libcc2rs::c_uselocale((locale).clone());
    let mut result: i64 = libcc2rs::c_wcstol((string).clone(), (end).clone(), base);
    libcc2rs::c_uselocale((old).clone());
    return result;
}
pub fn wcstoul_l_18(
    mut string: Ptr<i32>,
    mut end: Ptr<Ptr<i32>>,
    mut base: i32,
    mut locale: Ptr<CLocale>,
) -> u64 {
    let mut old: Ptr<CLocale> = libcc2rs::c_uselocale((locale).clone());
    let mut result: u64 = libcc2rs::c_wcstoul((string).clone(), (end).clone(), base);
    libcc2rs::c_uselocale((old).clone());
    return result;
}
pub fn wcstod_l_19(mut string: Ptr<i32>, mut end: Ptr<Ptr<i32>>, mut locale: Ptr<CLocale>) -> f64 {
    let mut old: Ptr<CLocale> = libcc2rs::c_uselocale((locale).clone());
    let mut result: f64 = libcc2rs::c_wcstod((string).clone(), (end).clone());
    libcc2rs::c_uselocale((old).clone());
    return result;
}
pub fn __cpp2rust_narrow_20(mut from: Ptr<i32>) -> Ptr<i8> {
    let next: Value<Ptr<i32>> = Rc::new(RefCell::new((from).clone()));
    let state: Value<__mbstate_t_struct> = Rc::new(RefCell::new(__mbstate_t_struct {
        __count: 0,
        __value: 0_u32,
    }));
    let mut size: usize = {
        wcsrtombs_15(
            Ptr::<i8>::null(),
            next.as_pointer(),
            0_usize,
            state.as_pointer(),
        )
    };
    if size == (-1_i32 as usize) {
        return Ptr::<i8>::null();
    }
    let mut to: Ptr<i8> = libcc2rs::c_malloc((size).wrapping_add(1_usize)).reinterpret_cast::<i8>();
    (*next.borrow_mut()) = (from).clone();
    {
        wcsrtombs_15(
            (to).clone(),
            next.as_pointer(),
            (size).wrapping_add(1_usize),
            state.as_pointer(),
        )
    };
    return to;
}
pub fn wcsftime_21(
    mut to: Ptr<i32>,
    mut size: usize,
    mut format: Ptr<i32>,
    mut time: Ptr<libcc2rs::Tm>,
) -> usize {
    let mut narrow: Ptr<i8> = { __cpp2rust_narrow_20((format).clone()) };
    if (narrow).is_null() {
        return 0_usize;
    }
    let mut bytes: Ptr<i8> =
        libcc2rs::c_malloc(((size).wrapping_mul(4_usize)).wrapping_add(1_usize))
            .reinterpret_cast::<i8>();
    let mut length: usize = 0_usize;
    if {
        let mut __tmp_1 = { ((size).wrapping_mul(4_usize)).wrapping_add(1_usize) };
        let mut __tmp_2 = { (narrow).clone() };
        let __dt = (time).with(|__tm| __tm.to_civil());
        let __text = match __dt {
            Ok(__d) => (__tmp_2).with_c_bytes(|__fmt| {
                __fmt
                    .utf8_chunks()
                    .map(|__c| {
                        jiff::fmt::strtime::format(__c.valid(), __d)
                            .map(|__s| [__s.as_bytes(), __c.invalid()].concat())
                    })
                    .collect::<Result<Vec<_>, _>>()
                    .map_or(Vec::new(), |__v| __v.concat())
            }),
            Err(_) => Vec::new(),
        };
        if __text.is_empty() || __text.len() + 1 > (__tmp_1) {
            0
        } else {
            (bytes).write_c_bytes(&__text);
            elem!(bytes, __text.len()).write(0);
            __text.len()
        }
    } != 0_usize
    {
        let next: Value<Ptr<i8>> = Rc::new(RefCell::new((bytes).clone()));
        let state: Value<__mbstate_t_struct> = Rc::new(RefCell::new(__mbstate_t_struct {
            __count: 0,
            __value: 0_u32,
        }));
        length = { mbsrtowcs_12((to).clone(), next.as_pointer(), size, state.as_pointer()) };
        if !((*next.borrow()).is_null()) {
            length = 0_usize;
        }
    }
    libcc2rs::c_free((bytes).to_any());
    libcc2rs::c_free((narrow).to_any());
    return length;
}
pub fn wcsftime_l_22(
    mut to: Ptr<i32>,
    mut size: usize,
    mut format: Ptr<i32>,
    mut time: Ptr<libcc2rs::Tm>,
    mut locale: Ptr<CLocale>,
) -> usize {
    let mut old: Ptr<CLocale> = libcc2rs::c_uselocale((locale).clone());
    let mut result: usize = { wcsftime_21((to).clone(), size, (format).clone(), (time).clone()) };
    libcc2rs::c_uselocale((old).clone());
    return result;
}
pub fn wctrans_23(mut name: Ptr<i8>) -> Ptr<i32> {
    if {
        let mut __it1 = (name).to_c_string_iterator();
        let mut __it2 = (Ptr::<i8>::from_string_literal(b"tolower")).to_c_string_iterator();
        loop {
            let __c1 = __it1.next();
            let __c2 = __it2.next();
            if __c1 != __c2 {
                break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
            }
            if __c1.is_none() {
                break 0;
            }
        }
    } == 0
    {
        return <Ptr<i32>>::from_int((1) as usize);
    }
    return <Ptr<i32>>::from_int(
        (if {
            let mut __it1 = (name).to_c_string_iterator();
            let mut __it2 = (Ptr::<i8>::from_string_literal(b"toupper")).to_c_string_iterator();
            loop {
                let __c1 = __it1.next();
                let __c2 = __it2.next();
                if __c1 != __c2 {
                    break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                }
                if __c1.is_none() {
                    break 0;
                }
            }
        } == 0
        {
            2_i64
        } else {
            0_i64
        }) as usize,
    );
}
pub fn wctrans_l_24(mut name: Ptr<i8>, mut locale: Ptr<CLocale>) -> Ptr<i32> {
    return { wctrans_23(name) };
}
pub fn towctrans_l_25(mut c: u32, mut mapping: Ptr<i32>, mut locale: Ptr<CLocale>) -> u32 {
    'switch: {
        match { mapping.to_int() as i64 } {
            __v if __v == 1_i64 => {
                return { towlower_l_foreign(c, locale) };
            }
            __v if __v == 2_i64 => {
                return { towupper_l_foreign(c, locale) };
            }
            _ => {
                return c;
            }
        }
    };
    0_u32
}
pub fn visit_26(mut node: AnyPtr, mut which: u32, mut closure: AnyPtr) {
    if (which == ((1_i32) as u32)) || (which == ((3_i32) as u32)) {
        {
            let __rhs = (node.reinterpret_cast::<Ptr<i32>>().read()).read();
            closure
                .reinterpret_cast::<i32>()
                .with_mut(|__v| *__v = *__v + __rhs)
        };
    }
}
pub fn cmp_27(mut a: AnyPtr, mut b: AnyPtr) -> i32 {
    return { a.reinterpret_cast::<i32>().read() } - { b.reinterpret_cast::<i32>().read() };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut a: f64 = 0.5_f64;
    let mut b: f32 = 0.25_f32;
    let mut c: f64 = 2_f64;
    let mut d: f64 = 9_f64;
    printf!(
        b"%g %g %g %g\n",
        (((0_f64).sin()) as f64) + ((a).cos() * 0_f64),
        ((b).sqrt()) as f64,
        ((c).powf(3_f64)) as f64,
        ((d).sqrt()) as f64
    );
    printf!(
        b"%g %g %g\n",
        ((-3_i32 as f64).abs()) as f64,
        ({ fadd_foreign(1.5_f64, 2_f64,) }) as f64,
        (libcc2rs::c_strtod(
            Ptr::<i8>::from_string_literal(b"2.5"),
            Ptr::<Ptr<i8>>::null()
        )) as f64
    );
    printf!(
        b"%.4f %.4f %.4f\n",
        ({ j0l_foreign(1_f64,) }) as f64,
        ({ gammal_foreign(5_f64,) }) as f64,
        ({ roundevenl_foreign(2.5_f64,) }) as f64
    );
    let sign: Value<i32> = Rc::new(RefCell::new(0_i32));
    printf!(
        b"%.4f %d %d\n",
        ({ lgammal_r_foreign(-0.5_f64, sign.as_pointer(),) }) as f64,
        *sign.borrow(),
        { finitel_foreign(1_f64,) }
    );
    printf!(
        b"%g %g %g %g %g\n",
        (1_f64) + (2_f64),
        (3_f64) * (4_f64),
        (1_f64) / (4_f64),
        (16_f64).sqrt(),
        (2_f64).mul_add(3_f64, 4_f64)
    );
    let mut z: ::libcc2rs::Complex<f64> = libcc2rs::c_clog10(
        <::libcc2rs::Complex<f64> as ::libcc2rs::CastFrom<f64>>::cast_from(100_f64),
    );
    printf!(b"%g %g\n", (z).re, (z).im);
    let mut w: ::libcc2rs::Complex<f32> = libcc2rs::c_csqrtf(
        <::libcc2rs::Complex<f32> as ::libcc2rs::CastFrom<f32>>::cast_from(-4_i32 as f32),
    );
    printf!(b"%g %g\n", ((w).re) as f64, ((w).im) as f64);
    let mut pointer: FnPtr<fn(f64) -> f64> = FnPtr::<fn(f64) -> f64>::new(fabsl_pointer_28);
    printf!(
        b"%g %d\n",
        ({ pointer.call(-7_i32 as f64,) }) as f64,
        ({ (pointer).clone() } == { FnPtr::<fn(f64) -> f64>::new(fabsl_pointer_28) }) as i32
    );
    let end: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    let mut loc: Ptr<CLocale> = libcc2rs::c_newlocale(
        (((((((((((1 << 0) | (1 << 1)) | (1 << 2)) | (1 << 3)) | (1 << 4)) | (1 << 5))
            | (1 << 7))
            | (1 << 8))
            | (1 << 9))
            | (1 << 10))
            | (1 << 11))
            | (1 << 12),
        Ptr::<i8>::from_string_literal(b"C"),
        Ptr::<CLocale>::null(),
    );
    printf!(
        b"%ld %lu %g %d\n",
        {
            wcstol_l_17(
                Ptr::<i32>::from_string_literal(&[49 as i32, 50 as i32, 120 as i32, 0 as i32]),
                end.as_pointer(),
                10,
                (loc).clone(),
            )
        },
        {
            wcstoul_l_18(
                Ptr::<i32>::from_string_literal(&[102 as i32, 102 as i32, 0 as i32]),
                Ptr::<Ptr<i32>>::null(),
                16,
                (loc).clone(),
            )
        },
        {
            wcstod_l_19(
                Ptr::<i32>::from_string_literal(&[49 as i32, 46 as i32, 53 as i32, 0 as i32]),
                Ptr::<Ptr<i32>>::null(),
                (loc).clone(),
            )
        },
        (((*end.borrow()).read()) == (120 as i32)) as i32
    );
    printf!(
        b"%jd %ju %lld\n",
        libcc2rs::c_wcstol(
            Ptr::<i32>::from_string_literal(&[45 as i32, 53 as i32, 0 as i32,]),
            Ptr::<Ptr<i32>>::null(),
            10
        ),
        libcc2rs::c_wcstoul(
            Ptr::<i32>::from_string_literal(&[53 as i32, 0 as i32,]),
            Ptr::<Ptr<i32>>::null(),
            10
        ),
        libcc2rs::c_wcstol(
            Ptr::<i32>::from_string_literal(&[55 as i32, 55 as i32, 0 as i32,]),
            Ptr::<Ptr<i32>>::null(),
            10
        )
    );
    printf!(
        b"%d %d\n",
        ((({
            wcschrnul_16(
                Ptr::<i32>::from_string_literal(&[97 as i32, 98 as i32, 99 as i32, 0 as i32]),
                122 as i32,
            )
        })
        .read())
            == 0) as i32,
        ((({
            wcschrnul_16(
                Ptr::<i32>::from_string_literal(&[97 as i32, 98 as i32, 99 as i32, 0 as i32]),
                98 as i32,
            )
        })
        .read())
            == (98 as i32)) as i32
    );
    printf!(
        b"%d\n",
        (({
            towctrans_l_25(
                (97 as i32) as u32,
                { wctrans_l_24(Ptr::<i8>::from_string_literal(b"toupper"), (loc).clone()) },
                (loc).clone(),
            )
        }) == ((65 as i32) as u32)) as i32
    );
    let tm: Value<libcc2rs::Tm> = Rc::new(RefCell::new(Default::default()));
    printf!(
        b"%d ",
        (((({
            strptime_l_4(
                Ptr::<i8>::from_string_literal(b"2024-03-05"),
                Ptr::<i8>::from_string_literal(b"%Y-%m-%d"),
                tm.as_pointer(),
                (loc).clone(),
            )
        })
        .read()) as i32)
            == 0) as i32
    );
    printf!(
        b"%d %d %d\n",
        { (*tm.borrow()).tm_year },
        { (*tm.borrow()).tm_mon },
        { (*tm.borrow()).tm_mday }
    );
    let text: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..20).map(|_| 0_i32).collect::<Box<[i32]>>()));
    printf!(
        b"%zu %ls\n",
        {
            wcsftime_l_22(
                text.decay(),
                20_usize,
                Ptr::<i32>::from_string_literal(&[37 as i32, 89 as i32, 0 as i32]),
                tm.as_pointer(),
                (loc).clone(),
            )
        },
        text.decay()
    );
    libcc2rs::c_freelocale((loc).clone());
    let mut q: imaxdiv_t = { __cpp2rust_imaxdiv_0(-17_i32 as i64, 5_i64) };
    printf!(b"%jd %jd\n", q.quot, q.rem);
    let dec: Value<i32> = Rc::new(RefCell::new(0_i32));
    let neg: Value<i32> = Rc::new(RefCell::new(0_i32));
    printf!(b"%s ", {
        qecvt_foreign(3.25_f64, 4, dec.as_pointer(), neg.as_pointer())
    });
    printf!(b"%d %d\n", *dec.borrow(), *neg.borrow());
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..40).map(|_| 0_i8).collect::<Box<[i8]>>()));
    printf!(b"%s\n", { qgcvt_foreign(2.5_f64, 5, buf.decay(),) });
    let mut m: Ptr<i8> = libcc2rs::c_aligned_alloc((64_usize).next_power_of_two(), 100_usize)
        .reinterpret_cast::<i8>();
    printf!(
        b"%d %d\n",
        ((m.to_int()).wrapping_rem(64_usize)) as i32,
        ({
            let mut __tmp_3 = { (m).to_any() };
            if (__tmp_3).is_null() {
                0
            } else {
                (__tmp_3).reinterpret_cast::<u8>().len()
            }
        } >= 100_usize) as i32
    );
    elem!(m, 99).write(1_i8);
    libcc2rs::c_free((m).to_any());
    m = libcc2rs::c_aligned_alloc(4096, 10_usize).reinterpret_cast::<i8>();
    printf!(b"%d\n", ((m.to_int()).wrapping_rem(4096_usize)) as i32);
    libcc2rs::c_free((m).to_any());
    m = libcc2rs::c_aligned_alloc(4096, (10_usize).next_multiple_of(4096)).reinterpret_cast::<i8>();
    elem!(m, 4095).write(2_i8);
    libcc2rs::c_free((m).to_any());
    let address: Value<libcc2rs::InAddr> = Rc::new(RefCell::new(libcc2rs::c_inet_makeaddr(
        127 as ::libc::in_addr_t,
        258 as ::libc::in_addr_t,
    )));
    printf!(
        b"%s %x %x\n",
        {
            Ptr::<i8>::alloc_c_str(
                std::net::Ipv4Addr::from(u32::from_be((*address.borrow()).s_addr))
                    .to_string()
                    .as_bytes(),
            )
        },
        {
            {
                let __address = (*address.borrow()).s_addr.to_be();
                __address & libcc2rs::host_mask(__address)
            }
        },
        {
            let __address = (*address.borrow()).s_addr.to_be();
            let __mask = libcc2rs::host_mask(__address);
            (__address & !__mask) >> __mask.count_ones()
        }
    );
    (*address.borrow_mut()) =
        libcc2rs::c_inet_makeaddr(12625921 as ::libc::in_addr_t, 7 as ::libc::in_addr_t);
    printf!(
        b"%s %x %x\n",
        {
            Ptr::<i8>::alloc_c_str(
                std::net::Ipv4Addr::from(u32::from_be((*address.borrow()).s_addr))
                    .to_string()
                    .as_bytes(),
            )
        },
        {
            {
                let __address = (*address.borrow()).s_addr.to_be();
                __address & libcc2rs::host_mask(__address)
            }
        },
        {
            let __address = (*address.borrow()).s_addr.to_be();
            let __mask = libcc2rs::host_mask(__address);
            (__address & !__mask) >> __mask.count_ones()
        }
    );
    let host: Value<Hostent> = Rc::new(RefCell::new(<Hostent>::zero_init()));
    let hp: Value<Ptr<Hostent>> = Rc::new(RefCell::new(Ptr::<Hostent>::null()));
    let error: Value<i32> = Rc::new(RefCell::new(0_i32));
    let space: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..2048).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let mut r: i32 = {
        let __entry = libcc2rs::c_gethostbyname(Ptr::<i8>::from_string_literal(b"localhost"));
        (error.as_pointer()).write(libcc2rs::h_errno());
        libcc2rs::copy_entry(__entry, host.as_pointer(), hp.as_pointer(), false)
    };
    printf!(
        b"%d %s %d\n",
        r,
        field!(*hp.borrow(), h_name).cloned(),
        (field!(*hp.borrow(), h_addrtype).read() == libc::AF_INET) as i32
    );
    (*hp.borrow_mut()) =
        libcc2rs::c_gethostbyname2(Ptr::<i8>::from_string_literal(b"127.0.0.1"), libc::AF_INET);
    printf!(
        b"%s %d\n",
        field!(*hp.borrow(), h_name).cloned(),
        (elem!(
            elem!(field!(*hp.borrow(), h_addr_list).cloned(), 0).read(),
            0
        )
        .read()) as i32
    );
    let home: Value<libcc2rs::InAddr> = Rc::new(RefCell::new({
        let mut __record: libcc2rs::InAddr = Default::default();
        __record.s_addr =
            (u32::to_be((2130706433 as ::libc::in_addr_t) as u32)) as ::libc::in_addr_t;
        __record
    }));
    (*hp.borrow_mut()) =
        libcc2rs::c_gethostbyaddr((home.as_pointer()).to_any(), 4usize as u32, libc::AF_INET);
    printf!(
        b"%d\n",
        ((!(*hp.borrow()).is_null()) && (field!(*hp.borrow(), h_length).read() == 4)) as i32
    );
    let serv: Value<Servent> = Rc::new(RefCell::new(<Servent>::zero_init()));
    let sp: Value<Ptr<Servent>> = Rc::new(RefCell::new(Ptr::<Servent>::null()));
    r = {
        let __entry = libcc2rs::c_getservbyname(
            Ptr::<i8>::from_string_literal(b"http"),
            Ptr::<i8>::from_string_literal(b"tcp"),
        );
        libcc2rs::copy_entry(__entry, serv.as_pointer(), sp.as_pointer(), false)
    };
    if !(*sp.borrow()).is_null() {
        printf!(
            b"%d %s %d\n",
            r,
            { field!(*sp.borrow(), s_name).cloned() },
            (u16::from_be({ field!(*sp.borrow(), s_port).read() as u16 })) as i32
        );
    } else {
        printf!(b"no services\n");
    }
    r = {
        let __entry = libcc2rs::c_getservbyname(
            Ptr::<i8>::from_string_literal(b"no-such"),
            Ptr::<i8>::from_string_literal(b"tcp"),
        );
        libcc2rs::copy_entry(__entry, serv.as_pointer(), sp.as_pointer(), false)
    };
    printf!(b"%d\n", ((*sp.borrow()).is_null()) as i32);
    let proto: Value<Protoent> = Rc::new(RefCell::new(<Protoent>::zero_init()));
    let pp: Value<Ptr<Protoent>> = Rc::new(RefCell::new(Ptr::<Protoent>::null()));
    r = {
        let __entry = libcc2rs::c_getprotobynumber(6);
        libcc2rs::copy_entry(__entry, proto.as_pointer(), pp.as_pointer(), false)
    };
    if !(*pp.borrow()).is_null() {
        printf!(b"%d %s\n", r, field!(*pp.borrow(), p_name).cloned());
    } else {
        printf!(b"no protocols\n");
    }
    ({ setprotoent_foreign(0) });
    let mut n: i32 = 0;
    'loop_: while !({
        (*pp.borrow_mut()) = libcc2rs::c_getprotoent();
        (*pp.borrow()).clone()
    })
    .is_null()
    {
        n.prefix_inc();
    }
    printf!(b"%d\n", n);
    {
        endprotoent_foreign()
    };
    let mut rp: Ptr<Rpcent> = libcc2rs::c_getrpcbynumber(100000);
    printf!(
        b"%s\n",
        if !(rp).is_null() {
            field!(rp, r_name).cloned()
        } else {
            Ptr::<i8>::from_string_literal(b"none")
        }
    );
    let mut np: Ptr<Netent> = libcc2rs::c_getnetbyname(Ptr::<i8>::from_string_literal(b"loopback"));
    printf!(
        b"%s\n",
        if !(np).is_null() {
            field!(np, n_name).cloned()
        } else {
            Ptr::<i8>::from_string_literal(b"none")
        }
    );
    let mut f: Ptr<CFile> = libcc2rs::c_tmpfile();
    match (Ptr::<i8>::from_string_literal(
        b"# no\nalice:x:1:2:A:/home/a:/bin/sh\nbad\nbob:x:3:4::/:/bin/false\n",
    ))
    .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    (f).with_mut(|__f| __f.rewind());
    let pw: Value<Ptr<libcc2rs::Passwd>> =
        Rc::new(RefCell::new(libcc2rs::c_fgetpwent((f).clone())));
    printf!(
        b"%s %d %s\n",
        field!(*pw.borrow(), pw_name).cloned(),
        field!(*pw.borrow(), pw_uid).read(),
        field!(*pw.borrow(), pw_dir).cloned()
    );
    let user: Value<libcc2rs::Passwd> = Rc::new(RefCell::new(Default::default()));
    r = libcc2rs::c_fgetpwent_r(
        (f).clone(),
        user.as_pointer(),
        space.decay(),
        ::std::mem::size_of::<[i8; 2048]>(),
        pw.as_pointer(),
    );
    printf!(b"%d %s %s\n", r, field!(*pw.borrow(), pw_name).cloned(), {
        (*user.borrow()).pw_shell.clone()
    });
    r = libcc2rs::c_fgetpwent_r(
        (f).clone(),
        user.as_pointer(),
        space.decay(),
        ::std::mem::size_of::<[i8; 2048]>(),
        pw.as_pointer(),
    );
    printf!(
        b"%d %d\n",
        (r == libc::ENOENT) as i32,
        ((*pw.borrow()).is_null()) as i32
    );
    libcc2rs::c_fclose((f).clone());
    f = libcc2rs::c_tmpfile();
    let members: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"x"),
        Ptr::<i8>::from_string_literal(b"y"),
        Ptr::<i8>::null(),
    ])));
    let g: Value<Group> = Rc::new(RefCell::new({
        let mut __record: Group = <Group>::zero_init();
        __record.gr_name = Ptr::<i8>::from_string_literal(b"wheel");
        __record.gr_passwd = Ptr::<i8>::from_string_literal(b"*");
        __record.gr_gid = 10_u32;
        __record.gr_mem = members.decay();
        __record
    }));
    printf!(b"%d\n", libcc2rs::c_putgrent(g.as_pointer(), (f).clone()));
    (f).with_mut(|__f| __f.rewind());
    {
        let mut __tmp_4 = { buf.decay() };
        if (40) <= 0 {
            Ptr::null()
        } else {
            let __max = ((40) - 1) as usize;
            let mut __dst = (__tmp_4).clone();
            let mut __count: usize = 0;
            let __prev_err = (f).with_mut(|__f| ::std::mem::take(&mut __f.err));
            while __count < __max {
                let __c = (f).getc();
                if __c < 0 {
                    break;
                }
                __dst.write(__c as i8);
                __dst += 1;
                __count += 1;
                if __c as u8 == b'\n' {
                    break;
                }
            }
            let __failed = (f).with_mut(|__f| {
                let __read_err = __f.err;
                __f.err |= __prev_err;
                __read_err
            });
            if __failed || (__max > 0 && __count == 0) {
                Ptr::null()
            } else {
                __dst.write(0);
                (__tmp_4).clone()
            }
        }
    };
    printf!(b"%s", buf.decay());
    (f).with_mut(|__f| __f.rewind());
    let gp: Value<Ptr<Group>> = Rc::new(RefCell::new(libcc2rs::c_fgetgrent((f).clone())));
    printf!(
        b"%s %d %s %s\n",
        field!(*gp.borrow(), gr_name).cloned(),
        field!(*gp.borrow(), gr_gid).read(),
        elem!(field!(*gp.borrow(), gr_mem).cloned(), 0).read(),
        elem!(field!(*gp.borrow(), gr_mem).cloned(), 1).read()
    );
    libcc2rs::c_fclose((f).clone());
    {
        setpwent_foreign()
    };
    r = libcc2rs::c_getpwent_r(
        user.as_pointer(),
        space.decay(),
        ::std::mem::size_of::<[i8; 2048]>(),
        pw.as_pointer(),
    );
    printf!(b"%d %s\n", r, { (*user.borrow()).pw_name.clone() });
    {
        endpwent_foreign()
    };
    let group: Value<Group> = Rc::new(RefCell::new(<Group>::zero_init()));
    {
        setgrent_foreign()
    };
    r = libcc2rs::c_getgrent_r(
        group.as_pointer(),
        space.decay(),
        ::std::mem::size_of::<[i8; 2048]>(),
        gp.as_pointer(),
    );
    printf!(b"%d %s\n", r, { (*group.borrow()).gr_name.clone() });
    {
        endgrent_foreign()
    };
    let table: Value<hsearch_data> = Rc::new(RefCell::new(hsearch_data {
        table: Ptr::<__cpp2rust_hash_entry>::null(),
        size: 0_u32,
        filled: 0_u32,
    }));
    printf!(b"%d\n", { hcreate_r_1(5_usize, table.as_pointer(),) });
    let keys: Value<Box<[Box<[i8]>]>> = Rc::new(RefCell::new(
        (0..9)
            .map(|_| (0..4).map(|_| 0_i8).collect::<Box<[i8]>>())
            .collect::<Box<[Box<[i8]>]>>(),
    ));
    let item: Value<TableEntry> = Rc::new(RefCell::new(<TableEntry>::zero_init()));
    let found: Value<Ptr<TableEntry>> = Rc::new(RefCell::new(Ptr::<TableEntry>::null()));
    {
        let mut i: i32 = 0;
        'loop_: while i < 8 {
            'for_body: {
                {
                    let mut __tmp_5 = { keys.decay().offset(i).decay() };
                    let __b = (Ptr::<i8>::from_string_literal(b"k%d")).with_c_bytes(|__fmt| {
                        libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(i).into()]))
                    });
                    (__tmp_5).write_c_bytes(&__b);
                    elem!(__tmp_5, __b.len()).write(0);
                    __b.len() as i32
                };
                (*item.borrow_mut()).key = keys.decay().offset(i).decay();
                (*item.borrow_mut()).data = (keys.decay().offset(i).decay()).to_any();
                let mut ok: i32 = {
                    hsearch_r_3(
                        { (*item.borrow()).clone() },
                        1_u32,
                        found.as_pointer(),
                        table.as_pointer(),
                    )
                };
                printf!(
                    b"%d%s",
                    ok,
                    if ok != 0 {
                        Ptr::<i8>::from_string_literal(b" ")
                    } else {
                        if (libcc2rs::cpp2rust_errno().read()) == libc::ENOMEM {
                            Ptr::<i8>::from_string_literal(b" full ")
                        } else {
                            Ptr::<i8>::from_string_literal(b"?")
                        }
                    }
                );
            }
            i.prefix_inc();
        }
    }
    (*item.borrow_mut()).key = Ptr::<i8>::from_string_literal(b"k3");
    printf!(b"\n%d ", {
        hsearch_r_3(
            { (*item.borrow()).clone() },
            0_u32,
            found.as_pointer(),
            table.as_pointer(),
        )
    });
    printf!(
        b"%s\n",
        field!(*found.borrow(), data)
            .cloned()
            .reinterpret_cast::<i8>()
            .to_array(4)
            .decay()
    );
    (*item.borrow_mut()).key = Ptr::<i8>::from_string_literal(b"no");
    printf!(
        b"%d %d\n",
        {
            hsearch_r_3(
                { (*item.borrow()).clone() },
                0_u32,
                found.as_pointer(),
                table.as_pointer(),
            )
        },
        ((libcc2rs::cpp2rust_errno().read()) == libc::ESRCH) as i32
    );
    {
        hdestroy_r_2(table.as_pointer())
    };
    let root: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    let values: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([5, 1, 9, 3])));
    let sum: Value<i32> = Rc::new(RefCell::new(0));
    {
        let mut i: i32 = 0;
        'loop_: while i < 4 {
            'for_body: {
                {
                    let __compare = FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(cmp_27);
                    libcc2rs::c_tsearch(
                        (values.decay().offset(i)).to_any(),
                        root.as_pointer(),
                        |__a, __b| __compare.call(__a, __b),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    {
        let __action = FnPtr::<fn(AnyPtr, u32, AnyPtr)>::new(visit_26);
        let __closure = (sum.as_pointer()).to_any();
        libcc2rs::c_twalk({ (*root.borrow()).clone() }, |__node, __visit, __depth| {
            __action.call(__node, __visit, __closure.clone())
        })
    };
    printf!(b"%d\n", *sum.borrow());
    printf!(
        b"%d %d\n",
        (({ ulimit_6(1_i32, Box::new([])) }) > 0_i64) as i32,
        (({ ulimit_6(99, Box::new([])) }) == (-1_i32 as i64)) as i32
    );
    0
}
pub fn fabsl_pointer_28(mut arg0: f64) -> f64 {
    return (arg0).abs();
}
libcc2rs::foreign_struct!(imaxdiv_t);
libcc2rs::foreign_struct!(rlimit);
::libcc2rs::foreign_function!(getrlimit_foreign = getrlimit(a0: u32 , a1: Ptr< rlimit > , ) -> i32 );
::libcc2rs::foreign_function!(setrlimit_foreign = setrlimit(a0: u32 , a1: Ptr< rlimit > , ) -> i32 );
::libcc2rs::foreign_function!(towlower_l_foreign = towlower_l(a0: u32 , a1: Ptr< CLocale > , ) -> u32 );
::libcc2rs::foreign_function!(towupper_l_foreign = towupper_l(a0: u32 , a1: Ptr< CLocale > , ) -> u32 );
::libcc2rs::foreign_function!(fadd_foreign = fadd(a0: f64 , a1: f64 , ) -> f32 );
::libcc2rs::foreign_function!(j0l_foreign = j0(a0: f64 , ) -> f64 );
::libcc2rs::foreign_function!(gammal_foreign = gamma(a0: f64 , ) -> f64 );
::libcc2rs::foreign_function!(roundevenl_foreign = roundeven(a0: f64 , ) -> f64 );
::libcc2rs::foreign_function!(lgammal_r_foreign = lgamma_r(a0: f64 , a1: Ptr< i32 > , ) -> f64 );
::libcc2rs::foreign_function!(finitel_foreign = finite(a0: f64 , ) -> i32 );
::libcc2rs::foreign_function!(qecvt_foreign = ecvt(a0: f64 , a1: i32 , a2: Ptr< i32 > , a3: Ptr< i32 > , ) -> Ptr< i8 > );
::libcc2rs::foreign_function!(qgcvt_foreign = gcvt(a0: f64 , a1: i32 , a2: Ptr< i8 > , ) -> Ptr< i8 > );
::libcc2rs::foreign_function!(setprotoent_foreign = setprotoent(a0: i32 , ) -> ());
::libcc2rs::foreign_function!(endprotoent_foreign = endprotoent() -> ());
::libcc2rs::foreign_function!(setpwent_foreign = setpwent() -> ());
::libcc2rs::foreign_function!(endpwent_foreign = endpwent() -> ());
::libcc2rs::foreign_function!(setgrent_foreign = setgrent() -> ());
::libcc2rs::foreign_function!(endgrent_foreign = endgrent() -> ());
pub fn __cpp2rust_init_globals() {}
