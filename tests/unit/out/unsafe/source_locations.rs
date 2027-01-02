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
pub struct std_source_location___impl {
    pub _M_file_name: *const libc::c_char,
    pub _M_function_name: *const libc::c_char,
    pub _M_line: u32,
    pub _M_column: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_source_location {
    location_: std_source_location___impl,
}
impl std_source_location {
    pub unsafe fn current(mut location: *const std_source_location___impl) -> std_source_location {
        object!(result, std_source_location::constructor_1());
        result.location_ = *(location as *const std_source_location___impl);
        return result;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).location_).write(std_source_location___impl {
            _M_file_name: c"".as_ptr(),
            _M_function_name: c"".as_ptr(),
            _M_line: 0_u32,
            _M_column: 0_u32,
        });
    }
    pub unsafe fn line(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_source_location;
        return (*this).location_._M_line;
    }
    pub unsafe fn column(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_source_location;
        return (*this).location_._M_column;
    }
    pub unsafe fn file_name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_source_location;
        return (*this).location_._M_file_name;
    }
    pub unsafe fn function_name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_source_location;
        return (*this).location_._M_function_name;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_alloc {
    pub __base: std_exception,
}
impl std_bad_alloc {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_alloc>(c"St9bad_alloc"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_alloc, __base) as *mut std_bad_alloc;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_alloc::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_alloc,
                __base
            ) as *const std_bad_alloc))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_alloc>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_alloc,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_alloc {
    unsafe fn delete_virtual(__p: *mut std_bad_alloc) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_alloc {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_alloc>) {
        let __p = this.as_ptr() as *mut std_bad_alloc;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_alloc {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_alloc;
        return c"std::bad_alloc".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_alloc>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_alloc>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_alloc;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_alloc::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_bad_array_new_length {
    pub __base: std_bad_alloc,
}
impl std_bad_array_new_length {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_array_new_length>(c"St20bad_array_new_length"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_array_new_length>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_alloc>() {
                return (base_ptr!(__p, __base) as *mut std_bad_alloc).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_array_new_length, __base.__base)
                as *mut std_bad_array_new_length;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_array_new_length::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_array_new_length,
                __base.__base
            )
                as *const std_bad_array_new_length))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_bad_array_new_length>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_array_new_length,
            __base.__base
        ) as *const std_exception))
    }
}
impl std_bad_array_new_length {
    unsafe fn delete_virtual(__p: *mut std_bad_array_new_length) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_array_new_length>) {
        let __p = this.as_ptr() as *mut std_bad_array_new_length;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_array_new_length {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_array_new_length;
        return c"std::bad_array_new_length".as_ptr();
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_bad_alloc::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_array_new_length>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_array_new_length;
        std_bad_alloc::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_array_new_length>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_array_new_length;
        std_bad_alloc::constructor_3(&raw mut (*this).__base, RvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_bad_array_new_length::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Entry_ {
    pub text: Vec<libc::c_char>,
    pub where_: std_source_location,
}
impl Entry_ {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Entry_>) {
        let _a0 = _a0.as_ptr() as *mut Entry_;
        (&raw mut (*this).text).write(std::mem::replace(&mut (*_a0).text, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text));
            }
        });
        (&raw mut (*this).where_).write((*_a0).where_);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).text).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text));
            }
        });
        std_source_location::constructor_1(&raw mut (*this).where_);
    }
}
pub static mut entries_1: std::cell::LazyCell<CxxVector<Entry_>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: CxxVector<Entry_> = {
                let mut __v: CxxVector<Entry_> = ZeroInitialization::zero_init();
                Constructor::construct(&raw mut __v, ());
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut entries_1),
                ))
            });
            __static
        }
    });
pub unsafe fn note_2(v: LvalueRef<Const<i32>>, mut l: std_source_location) {
    let v = v.as_ptr() as *const i32;
    {
        temporary!(__tmp_0: Entry_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut entries_1))).bind_lvalue(),
            (temporary!(
                __tmp_0 = Entry_ {
                    text: i32::format_into(*v, &mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as libc::c_char)
                        .chain([0])
                        .collect::<Vec<_>>(),
                    where_: l,
                }
            ))
            .bind_rvalue(),
        )
    };
}
pub unsafe fn note_3(v: LvalueRef<Const<f64>>, mut l: std_source_location) {
    let v = v.as_ptr() as *const f64;
    {
        temporary!(__tmp_1: Entry_ = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut entries_1))).bind_lvalue(),
            (temporary!(
                __tmp_1 = Entry_ {
                    text: libcc2rs::format_c(b"%f", &[VaArg::Double((*v) as f64)])
                        .into_iter()
                        .map(|__b| __b as libc::c_char)
                        .chain([0])
                        .collect::<Vec<_>>(),
                    where_: l,
                }
            ))
            .bind_rvalue(),
        )
    };
}
pub unsafe fn line_of_4(mut l: i32) -> i32 {
    return l;
}
pub unsafe fn caller_5(mut f: *const libc::c_char) -> *const libc::c_char {
    return f;
}
pub unsafe fn file_6(mut f: *const libc::c_char) -> *const libc::c_char {
    let mut s: *const libc::c_char =
        libc::strrchr(f, ('/' as libc::c_char) as i32) as *const libc::c_char;
    return if !(s).is_null() {
        s.offset((1) as isize)
    } else {
        f
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Tracked {
    pub line: i32,
    pub at: std_source_location,
}
impl Tracked {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).line).write(29_u32 as i32);
        (&raw mut (*this).at).write(std_source_location::current(&std_source_location___impl {
            _M_file_name: c"source_locations.cpp".as_ptr(),
            _M_function_name: c"Tracked::Tracked()".as_ptr(),
            _M_line: 29_u32,
            _M_column: 3_u32,
        }
            as *const std_source_location___impl));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).line).write(-1_i32);
        (&raw mut (*this).at).write(std_source_location::current(&std_source_location___impl {
            _M_file_name: c"source_locations.cpp".as_ptr(),
            _M_function_name: c"Tracked::Tracked(int)".as_ptr(),
            _M_line: 30_u32,
            _M_column: 3_u32,
        }
            as *const std_source_location___impl));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Agg {
    pub v: i32,
    pub line: i32,
}
impl Agg {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Agg {
    fn default() -> Self {
        unsafe {
            Agg {
                v: 0_i32,
                line: (32_u32 as i32),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Error {
    m_: Vec<libc::c_char>,
    l_: std_source_location,
}
impl Error {
    pub unsafe fn constructor_1(
        this: *mut Self,
        m: ParameterObject<Vec<libc::c_char>>,
        mut l: std_source_location,
    ) {
        let m = m.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).m_).write(std::mem::replace(&mut (*m), vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).m_));
            }
        });
        (&raw mut (*this).l_).write(l);
    }
    pub unsafe fn print(this: LvalueRef<Const<Self>>) {
        let this = this.as_ptr() as *const Error;
        libc::printf(
            c"%s at %u:%u\n".as_ptr() as *const libc::c_char,
            ((*this).m_).as_ptr(),
            std_source_location::line(LvalueRef::bind(&raw const (*this).l_)),
            std_source_location::column(LvalueRef::bind(&raw const (*this).l_)),
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Error>) {
        let _a0 = _a0.as_ptr() as *mut Error;
        (&raw mut (*this).m_).write(std::mem::replace(&mut (*_a0).m_, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).m_));
            }
        });
        (&raw mut (*this).l_).write((*_a0).l_);
    }
}
pub unsafe fn fails_7() {
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std_source_location___impl = ZeroInitialization::zero_init());
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut Error = Box::leak(Box::new(<Error>::zero_init()));
                Error::constructor_1(
                    __p,
                    ParameterObject::bind(temporary!(
                        __tmp_2 = std::slice::from_raw_parts(
                            c"bad".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"bad".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    )),
                    std_source_location::current(
                        &(*(temporary!(
                            __tmp_3 = std_source_location___impl {
                                _M_file_name: c"source_locations.cpp".as_ptr(),
                                _M_function_name: c"void fails()".as_ptr(),
                                _M_line: 50_u32,
                                _M_column: 29_u32,
                            }
                        ))) as *const std_source_location___impl,
                    ),
                );
                __p
            },
            "Error",
            [("5Error", |__p| Box::new(__p))],
        )
    };
}
pub static mut global_8: std::cell::LazyCell<std_source_location> =
    std::cell::LazyCell::new(|| unsafe {
        {
            temporary!(__tmp_4: std_source_location___impl = ZeroInitialization::zero_init());
            std_source_location::current(
                &(*(temporary!(
                    __tmp_4 = std_source_location___impl {
                        _M_file_name: c"source_locations.cpp".as_ptr(),
                        _M_function_name: c"".as_ptr(),
                        _M_line: 51_u32,
                        _M_column: 38_u32,
                    }
                ))) as *const std_source_location___impl,
            )
        }
    });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std_source_location___impl = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_5 = 1);
            note_2(
                LvalueRef::bind(&mut __tmp_5),
                std_source_location::current(
                    &(*(temporary!(
                        __tmp_6 = std_source_location___impl {
                            _M_file_name: c"source_locations.cpp".as_ptr(),
                            _M_function_name: c"int main()".as_ptr(),
                            _M_line: 53_u32,
                            _M_column: 3_u32,
                        }
                    ))) as *const std_source_location___impl,
                ),
            )
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (2) {
            'for_body: {
                {
                    temporary!(__tmp_7: f64 = ZeroInitialization::zero_init());
                    temporary!(__tmp_8: std_source_location___impl = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_7 = (i as f64) * (2.5_f64));
                        note_3(
                            LvalueRef::bind(&mut __tmp_7),
                            std_source_location::current(
                                &(*(temporary!(
                                    __tmp_8 = std_source_location___impl {
                                        _M_file_name: c"source_locations.cpp".as_ptr(),
                                        _M_function_name: c"int main()".as_ptr(),
                                        _M_line: 55_u32,
                                        _M_column: 5_u32,
                                    }
                                )))
                                    as *const std_source_location___impl,
                            ),
                        )
                    }
                };
            }
            i.prefix_inc();
        }
    }
    {
        let mut __begin1: RandomAccessIterator<Entry_> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut entries_1)).begin();
        let mut __end1: RandomAccessIterator<Entry_> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut entries_1)).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let e: *mut Entry_ =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Entry_));
            libc::printf(
                c"%s %u\n".as_ptr() as *const libc::c_char,
                ((*e).text).as_ptr(),
                std_source_location::line(LvalueRef::bind(&raw const (*e).where_)),
            );
        }
    }
    libc::printf(
        c"%d %d %s %s\n".as_ptr() as *const libc::c_char,
        line_of_4(58_u32 as i32),
        line_of_4(3),
        caller_5(c"main".as_ptr()),
        file_6(c"source_locations.cpp".as_ptr()),
    );
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, 59_u32);
    object!(t, Tracked::constructor_1());
    object!(u, Tracked::constructor_2(1));
    libc::printf(
        c"%d %u %d %u\n".as_ptr() as *const libc::c_char,
        t.line,
        std_source_location::line(LvalueRef::bind(&raw const t.at)),
        u.line,
        std_source_location::line(LvalueRef::bind(&raw const u.at)),
    );
    let mut a: Agg = Agg {
        v: 1,
        line: (63_u32 as i32),
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, a.line);
    match ::libcc2rs::catch::<()>(&["5Error"], || unsafe {
        fails_7();
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut Error>("5Error") {
                let e: *const Error = __thrown;
                Error::print(LvalueRef::bind(&raw const (*e)));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(none, std_source_location::constructor_1());
    libc::printf(
        c"[%s] [%s] %u\n".as_ptr() as *const libc::c_char,
        std_source_location::file_name(LvalueRef::bind(&raw const none)),
        std_source_location::function_name(LvalueRef::bind(&raw const none)),
        std_source_location::line(LvalueRef::bind(&raw const none)),
    );
    let c: std_source_location = {
        temporary!(__tmp_9: std_source_location___impl = ZeroInitialization::zero_init());
        std_source_location::current(
            &(*(temporary!(
                __tmp_9 = std_source_location___impl {
                    _M_file_name: c"source_locations.cpp".as_ptr(),
                    _M_function_name: c"int main()".as_ptr(),
                    _M_line: 73_u32,
                    _M_column: 22_u32,
                }
            ))) as *const std_source_location___impl,
        )
    };
    const _: () = assert!(true, "c.line() > 10");;
    libc::printf(
        c"%u %u\n".as_ptr() as *const libc::c_char,
        std_source_location::line(LvalueRef::bind(&raw const c)),
        std_source_location::line(LvalueRef::bind(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut global_8)),
        )),
    );
    let mut copy: std_source_location = c;
    copy = none;
    libc::printf(
        c"%u\n".as_ptr() as *const libc::c_char,
        std_source_location::line(LvalueRef::bind(&raw const copy)),
    );
    let mut l: FnPtr<fn(std_source_location) -> u32> =
        FnPtr::<fn(std_source_location) -> u32>::new(|mut s: std_source_location| -> u32 {
            unsafe {
                return std_source_location::line(LvalueRef::bind(&raw const s));
            }
        });
    {
        temporary!(__tmp_10: std_source_location___impl = ZeroInitialization::zero_init());
        libc::printf(
            c"%u\n".as_ptr() as *const libc::c_char,
            l.call(std_source_location::current(
                &(*(temporary!(
                    __tmp_10 = std_source_location___impl {
                        _M_file_name: c"source_locations.cpp".as_ptr(),
                        _M_function_name: c"int main()".as_ptr(),
                        _M_line: 82_u32,
                        _M_column: 29_u32,
                    }
                ))) as *const std_source_location___impl,
            )) as u32,
        )
    };
    0
}
pub unsafe fn throwing_allocator_allocate_9(
    self_: LvalueRef<CxxAllocator<Entry_>>,
    mut n: usize,
) -> *mut Entry_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Entry_>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<Entry_>() as u64)
            as usize)
    {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_array_new_length =
                    Box::leak(Box::new(<std_bad_array_new_length>::zero_init()));
                std_bad_array_new_length::constructor_1(__p);
                __p
            },
            "std::bad_array_new_length",
            [
                ("St20bad_array_new_length", |__p| Box::new(__p)),
                ("St9bad_alloc", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_bad_alloc)
                }),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                }),
            ],
        );
    }
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<Entry_>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_10();
    }
    return <CxxAllocator<Entry_> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_bad_alloc_10() {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_bad_alloc = Box::leak(Box::new(<std_bad_alloc>::zero_init()));
            std_bad_alloc::constructor_1(__p);
            __p
        },
        "std::bad_alloc",
        [
            ("St9bad_alloc", |__p| Box::new(__p)),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_exception)
            }),
        ],
    );
}
impl Constructor<(RvalueRef<Self>,)> for Entry_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Entry_::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const entries_1);
    std::cell::LazyCell::force(&*&raw const global_8);
}
