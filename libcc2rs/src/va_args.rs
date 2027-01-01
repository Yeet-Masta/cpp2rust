// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use std::any::Any;
use std::ffi::c_void;
use std::rc::Rc;

use crate::rc::Ptr;
use crate::void::AnyPtr;

#[derive(Clone)]
pub enum VaArg {
    Int(i32),
    UInt(u32),
    Long(i64),
    ULong(u64),
    Double(f64),
    RawPtr(*mut c_void),
    Ptr(AnyPtr),
    Record(Rc<dyn Any>),
    /// A record of the refcount model, which may have another type with the same
    /// layout where it is read.
    Object(AnyPtr),
}

macro_rules! impl_va_arg_from {
    (direct: $($ty:ty => $variant:ident),*) => {$(
        impl From<$ty> for VaArg {
            fn from(v: $ty) -> Self { VaArg::$variant(v) }
        }
    )*};
    (promote: $($ty:ty => $variant:ident as $cast:ty),*) => {$(
        impl From<$ty> for VaArg {
            fn from(v: $ty) -> Self { VaArg::$variant(v as $cast) }
        }
    )*};
}

impl_va_arg_from!(direct: i32 => Int, u32 => UInt, i64 => Long, u64 => ULong, f64 => Double, AnyPtr => Ptr);
impl_va_arg_from!(promote: i8 => Int as i32, i16 => Int as i32, u8 => UInt as u32, u16 => UInt as u32, f32 => Double as f64, usize => ULong as u64, isize => Long as i64);

impl<T> From<*mut T> for VaArg {
    fn from(v: *mut T) -> Self {
        VaArg::RawPtr(v as *mut c_void)
    }
}
impl<T> From<*const T> for VaArg {
    fn from(v: *const T) -> Self {
        VaArg::RawPtr(v as *mut c_void)
    }
}

impl<T: crate::reinterpret::ByteRepr + 'static> From<crate::rc::Ptr<T>> for VaArg {
    fn from(v: crate::rc::Ptr<T>) -> Self {
        VaArg::Ptr(v.to_any())
    }
}

impl crate::reinterpret::ByteRepr for VaArg {
    const IS_OBJECT: bool = true;
}

/// The `va_list`, which points to its next argument.
pub trait VaArgs {
    fn next_arg(&mut self) -> VaArg;

    fn arg<T: VaArgGet>(&mut self) -> T {
        T::get(&self.next_arg())
    }
}

impl VaArgs for std::slice::Iter<'_, VaArg> {
    fn next_arg(&mut self) -> VaArg {
        self.next().expect("va_arg: missing argument").clone()
    }
}

impl VaArgs for Ptr<VaArg> {
    fn next_arg(&mut self) -> VaArg {
        let val = self.with(VaArg::clone);
        *self = self.offset(1);
        val
    }
}

impl VaArgs for *const VaArg {
    fn next_arg(&mut self) -> VaArg {
        unsafe {
            let val = (**self).clone();
            *self = self.add(1);
            val
        }
    }
}

impl VaArg {
    /// The C string at a pointer argument, or its first `limit` bytes.
    pub(crate) fn c_bytes(&self, limit: usize) -> Vec<u8> {
        match self {
            VaArg::Ptr(p) if p.to_int() == 0 => b"(null)".to_vec(),
            VaArg::Ptr(p) => {
                let p = p.reinterpret_cast::<i8>();
                if limit == usize::MAX {
                    return p.with_c_bytes(<[u8]>::to_vec);
                }
                (0..limit as isize)
                    .map(|i| p.offset(i).read() as u8)
                    .take_while(|&c| c != 0)
                    .collect()
            }
            VaArg::RawPtr(p) if p.is_null() => b"(null)".to_vec(),
            VaArg::RawPtr(p) => {
                let p = *p as *const u8;
                (0..limit)
                    .map(|i| unsafe { *p.add(i) })
                    .take_while(|&c| c != 0)
                    .collect()
            }
            _ => panic!("expected a string argument"),
        }
    }

    /// The wide character `index` of the string at a pointer argument.
    pub(crate) fn wide_char(&self, index: isize) -> i32 {
        match self {
            VaArg::Ptr(p) => p.reinterpret_cast::<i32>().offset(index).read(),
            VaArg::RawPtr(p) => unsafe { *(*p as *const i32).offset(index) },
            _ => panic!("expected a string argument"),
        }
    }

    /// Writes to the object at a pointer argument.
    pub(crate) fn store<T>(&self, value: T)
    where
        T: crate::ByteRepr + crate::TriviallyCopyable + 'static,
    {
        match self {
            VaArg::RawPtr(p) => unsafe { (*p as *mut T).write_unaligned(value) },
            _ => Ptr::<T>::get(self).write(value),
        }
    }

    /// Writes the bytes to the array at a pointer argument.
    pub(crate) fn store_bytes(&self, bytes: &[u8]) {
        match self {
            VaArg::RawPtr(p) => unsafe {
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), *p as *mut u8, bytes.len());
            },
            _ => Ptr::<i8>::get(self).write_c_bytes(bytes),
        }
    }

    /// Writes the wide characters to the array at a pointer argument.
    pub(crate) fn store_wide(&self, characters: &[i32]) {
        match self {
            VaArg::RawPtr(p) => unsafe {
                std::ptr::copy_nonoverlapping(
                    characters.as_ptr(),
                    *p as *mut i32,
                    characters.len(),
                );
            },
            _ => {
                let to = Ptr::<i32>::get(self);
                for (i, &c) in characters.iter().enumerate() {
                    to.offset(i).write(c);
                }
            }
        }
    }
}

pub trait VaArgGet {
    fn get(v: &VaArg) -> Self;
}

macro_rules! impl_va_arg_get {
    (int: $($ty:ty),*) => {$(
        impl VaArgGet for $ty {
            fn get(v: &VaArg) -> Self {
                match v {
                    VaArg::Int(n) => *n as Self,
                    VaArg::UInt(n) => *n as Self,
                    VaArg::Long(n) => *n as Self,
                    VaArg::ULong(n) => *n as Self,
                    _ => panic!("VaArgGet: expected integer"),
                }
            }
        }
    )*};
    (float: $($ty:ty),*) => {$(
        impl VaArgGet for $ty {
            fn get(v: &VaArg) -> Self {
                match v {
                    VaArg::Double(n) => *n as Self,
                    VaArg::Int(n) => *n as Self,
                    VaArg::Long(n) => *n as Self,
                    _ => panic!("VaArgGet: expected float"),
                }
            }
        }
    )*};
}

pub fn va_record<T: Any>(v: T) -> VaArg {
    VaArg::Record(Rc::new(v))
}

pub fn va_record_get<T: Any + Clone>(v: &VaArg) -> T {
    match v {
        VaArg::Record(r) => r
            .downcast_ref::<T>()
            .expect("VaArgGet: record type mismatch")
            .clone(),
        _ => panic!("VaArgGet: expected record"),
    }
}

pub fn va_object<T: crate::ByteRepr + 'static>(v: T) -> VaArg {
    VaArg::Object(Ptr::alloc(v).to_any())
}

pub fn va_object_get<T: crate::ByteRepr + Clone + 'static>(v: &VaArg) -> T {
    match v {
        VaArg::Object(object) => object.reinterpret_cast::<T>().with(Clone::clone),
        _ => panic!("VaArgGet: expected record"),
    }
}

impl_va_arg_get!(int: i8, i16, i32, i64, u8, u16, u32, u64);
impl_va_arg_get!(float: f32, f64);

macro_rules! impl_va_arg_wide {
    ($($ty:ident $other:ident),*) => {$(
        impl From<$ty> for VaArg {
            fn from(v: $ty) -> Self { va_record(v) }
        }
        impl VaArgGet for $ty {
            fn get(v: &VaArg) -> Self {
                match v {
                    VaArg::Record(r) if r.is::<$other>() => va_record_get::<$other>(v) as $ty,
                    _ => va_record_get(v),
                }
            }
        }
    )*};
}
impl_va_arg_wide!(i128 u128, u128 i128);

impl<T> VaArgGet for *mut T {
    fn get(v: &VaArg) -> Self {
        match v {
            VaArg::RawPtr(p) => *p as Self,
            _ => panic!("VaArgGet: expected pointer"),
        }
    }
}
impl<T> VaArgGet for *const T {
    fn get(v: &VaArg) -> Self {
        match v {
            VaArg::RawPtr(p) => *p as Self,
            _ => panic!("VaArgGet: expected pointer"),
        }
    }
}

impl<T: 'static + crate::ByteRepr> VaArgGet for crate::rc::Ptr<T> {
    fn get(v: &VaArg) -> Self {
        match v {
            VaArg::Ptr(any) => any.reinterpret_cast::<T>(),
            _ => panic!("VaArgGet: expected Ptr"),
        }
    }
}

impl VaArgGet for AnyPtr {
    fn get(v: &VaArg) -> Self {
        match v {
            VaArg::Ptr(any) => any.clone(),
            _ => panic!("VaArgGet: expected Ptr"),
        }
    }
}

impl<T: crate::fn_ptr::FnSig> From<crate::FnPtr<T>> for VaArg {
    fn from(v: crate::FnPtr<T>) -> Self {
        VaArg::Ptr(v.to_any())
    }
}

impl<T: crate::fn_ptr::FnSig> VaArgGet for crate::FnPtr<T> {
    fn get(v: &VaArg) -> Self {
        match v {
            VaArg::Ptr(any) => any.cast_fn::<T>().expect("VaArgGet: FnPtr type mismatch"),
            _ => panic!("VaArgGet: expected FnPtr"),
        }
    }
}
