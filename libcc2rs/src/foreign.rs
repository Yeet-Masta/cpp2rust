// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of C that have no translation rule, but whose arguments and
// result have the same representation in Rust.

use std::ffi::{CStr, c_char, c_void};

use crate::{AnyPtr, ByteRepr, Ptr, cpp2rust_errno, cpp2rust_errno_unsafe};

// Defines a function that calls the one of C and has the ABI of Rust, like those
// of the program, as in foreign_function_unsafe!(getpid_foreign = getpid() -> i32).
// The program has one definition, so all the pointers to it are equal.
#[macro_export]
macro_rules! foreign_function_unsafe {
    ($name:ident = $function:ident($($arg:ident: $type:ty),* $(,)?) -> $result:ty) => {
        #[allow(clippy::missing_safety_doc, clippy::too_many_arguments, clippy::unused_unit)]
        pub unsafe fn $name($($arg: $type),*) -> $result {
            unsafe extern "C" {
                fn $function($($arg: $type),*) -> $result;
            }
            unsafe { $function($($arg),*) }
        }
    };
    // A variadic function can't be called by another, so this is that of C.
    ($name:ident = $function:ident($($arg:ident: $type:ty,)* ...) -> $result:ty) => {
        unsafe extern "C" {
            #[link_name = stringify!($function)]
            pub fn $name($($arg: $type,)* ...) -> $result;
        }
    };
}

// What a pointer points to may be given after its type, as in
// foreign_function!(f_foreign = f(a: Ptr<i8>[ForeignExtent::String]) -> i32).
#[macro_export]
macro_rules! foreign_function {
    ($name:ident = $function:ident(
        $($arg:ident: $type:ty $([$extent:expr])?),* $(,)?
    ) -> !) => {
        #[allow(clippy::too_many_arguments)]
        pub fn $name($($arg: $type),*) -> ! {
            unsafe extern "C" {
                fn $function($($arg: <$type as $crate::ForeignArg>::Type),*) -> !;
            }
            $(let $arg = $crate::foreign_argument!($arg $(, $extent)?);)*
            unsafe { $function($(<$type as $crate::ForeignArg>::get_foreign(&$arg)),*) }
        }
    };
    ($name:ident = $function:ident(
        $($arg:ident: $type:ty $([$extent:expr])?),* $(,)?
    ) -> $result:ty) => {
        #[allow(clippy::too_many_arguments, clippy::unused_unit)]
        pub fn $name($($arg: $type),*) -> $result {
            unsafe extern "C" {
                fn $function(
                    $($arg: <$type as $crate::ForeignArg>::Type),*
                ) -> <$result as $crate::ForeignResult>::Type;
            }
            $(let $arg = $crate::foreign_argument!($arg $(, $extent)?);)*
            let result = $crate::without_foreign_turn(|| unsafe {
                $function($(<$type as $crate::ForeignArg>::get_foreign(&$arg)),*)
            });
            let find = |_address| {
                None$(.or_else(|| {
                    <$type as $crate::ForeignArg>::find_foreign(&$arg, _address)
                }))*
            };
            unsafe { $crate::ForeignResult::from_foreign(result, find) }
        }
    };
}

#[macro_export]
macro_rules! foreign_argument {
    ($arg:ident) => {
        $crate::foreign_argument!($arg, $crate::ForeignExtent::Rest)
    };
    ($arg:ident, $extent:expr) => {
        $crate::ForeignArg::hold_foreign($arg, $extent)
    };
}

// What a function gets a copy of for a pointer argument.
#[derive(Clone, Copy)]
pub enum ForeignExtent {
    // The rest of the array.
    Rest,
    // A constant C string.
    String,
}

// An argument in the refcount model.
pub trait ForeignArg {
    type Type;
    type Held;

    fn hold_foreign(self, extent: ForeignExtent) -> Self::Held;
    fn get_foreign(held: &Self::Held) -> Self::Type;

    // The pointer of the program for an address in the copy.
    fn find_foreign(_held: &Self::Held, _address: usize) -> Option<AnyPtr> {
        None
    }
}

// A result in the refcount model.
pub trait ForeignResult {
    type Type;

    /// # Safety
    /// A function of C returned the value.
    unsafe fn from_foreign(value: Self::Type, find: impl FnOnce(usize) -> Option<AnyPtr>) -> Self;
}

macro_rules! scalar_results {
    ($($type:ty)*) => {$(
        impl ForeignResult for $type {
            type Type = $type;

            unsafe fn from_foreign(value: $type, _find: impl FnOnce(usize) -> Option<AnyPtr>) -> $type {
                value
            }
        }
    )*};
}
scalar_results!(() bool i8 u8 i16 u16 i32 u32 i64 u64 isize usize f32 f64);

// A string is in an argument, or else a copy of the one that the function
// returns.
macro_rules! string_results {
    ($($type:ty)*) => {$(
        impl ForeignResult for Ptr<$type> {
            type Type = *const c_char;

            unsafe fn from_foreign(
                value: *const c_char,
                find: impl FnOnce(usize) -> Option<AnyPtr>,
            ) -> Self {
                if value.is_null() {
                    return Ptr::null();
                }
                let pointer = find(value.addr()).unwrap_or_else(|| {
                    Ptr::<i8>::alloc_c_str(unsafe { CStr::from_ptr(value) }.to_bytes()).to_any()
                });
                pointer.reinterpret_cast()
            }
        }
    )*};
}
string_results!(i8 u8);

macro_rules! scalar_args {
    ($($type:ty)*) => {$(
        impl ForeignArg for $type {
            type Type = $type;
            type Held = $type;

            fn hold_foreign(self, _extent: ForeignExtent) -> $type {
                self
            }

            fn get_foreign(held: &$type) -> $type {
                *held
            }
        }
    )*};
}
scalar_args!(bool i8 u8 i16 u16 i32 u32 i64 u64 isize usize f32 f64);

// The objects that a pointer argument can point to. The function gets a pointer
// to a copy.
pub trait ForeignPointee: ByteRepr + Sized {
    fn copy_foreign(pointer: Ptr<Self>, _extent: ForeignExtent) -> ForeignCopy {
        ForeignCopy::of_objects(pointer)
    }
}

impl<T: ForeignPointee> ForeignArg for Ptr<T> {
    type Type = *mut c_void;
    type Held = Option<ForeignCopy>;

    fn hold_foreign(self, extent: ForeignExtent) -> Option<ForeignCopy> {
        (!self.is_null()).then(|| T::copy_foreign(self, extent))
    }

    fn get_foreign(held: &Option<ForeignCopy>) -> *mut c_void {
        held.as_ref()
            .map_or(std::ptr::null_mut(), |copy| copy.start.cast())
    }

    fn find_foreign(held: &Option<ForeignCopy>, address: usize) -> Option<AnyPtr> {
        held.as_ref()?.find(address)
    }
}

impl ForeignArg for AnyPtr {
    type Type = *mut c_void;
    type Held = Option<ForeignCopy>;

    fn hold_foreign(self, _extent: ForeignExtent) -> Option<ForeignCopy> {
        (!self.is_null()).then(|| ForeignCopy::of_bytes(self.reinterpret_cast()))
    }

    fn get_foreign(held: &Option<ForeignCopy>) -> *mut c_void {
        Ptr::<u8>::get_foreign(held)
    }

    fn find_foreign(held: &Option<ForeignCopy>, address: usize) -> Option<AnyPtr> {
        Ptr::<u8>::find_foreign(held, address)
    }
}

macro_rules! foreign_numbers {
    ($($type:ty)*) => {$(
        impl ForeignPointee for $type {}
    )*};
}
foreign_numbers!(i16 u16 i32 u32 i64 u64 isize usize f32 f64);

macro_rules! foreign_characters {
    ($($type:ty)*) => {$(
        impl ForeignPointee for $type {
            fn copy_foreign(pointer: Ptr<Self>, extent: ForeignExtent) -> ForeignCopy {
                let bytes = match extent {
                    ForeignExtent::String => {
                        let mut bytes = pointer.to_c_u8_bytes();
                        bytes.push(0);
                        bytes
                    }
                    ForeignExtent::Rest => pointer.with_slice(rest(&pointer), |characters| {
                        characters.iter().map(|&c| c as u8).collect()
                    }),
                };
                ForeignCopy::new(pointer, bytes, 1)
            }
        }
    )*};
}
foreign_characters!(i8 u8);

// A C struct whose bytes are the same in both languages.
#[macro_export]
macro_rules! foreign_struct {
    ($type:ty) => {
        impl $crate::ForeignPointee for $type {}
    };
}

foreign_struct!(crate::CFdSet);
foreign_struct!(crate::In6Addr);
foreign_struct!(crate::InAddr);
foreign_struct!(crate::Pollfd);
foreign_struct!(crate::SockaddrIn);
foreign_struct!(crate::SockaddrIn6);
foreign_struct!(crate::SockaddrStorage);
foreign_struct!(crate::SockaddrUn);
foreign_struct!(crate::Termios);
foreign_struct!(crate::Timespec);
foreign_struct!(crate::Timeval);
foreign_struct!(crate::Winsize);

// It is a part of a larger object.
impl ForeignPointee for crate::Sockaddr {
    fn copy_foreign(pointer: Ptr<Self>, _extent: ForeignExtent) -> ForeignCopy {
        ForeignCopy::of_bytes(pointer.reinterpret_cast())
    }
}

// The number of elements from the pointer to the end of its array.
fn rest<T: ByteRepr>(pointer: &Ptr<T>) -> usize {
    pointer.len().saturating_sub(pointer.get_offset())
}

// Writes the new bytes of the elements that aren't like the old ones.
type WriteChanges = Box<dyn Fn(&[u8], &[u8])>;

// A copy of objects. The changes that the function makes to it are written to
// them after the call. The copy ends where a page that can't be accessed starts,
// so a function that goes past its end stops the program.
pub struct ForeignCopy {
    start: *mut u8,
    pages: *mut c_void,
    size_of_pages: usize,
    original: Vec<u8>,
    write: WriteChanges,
    find: Box<dyn Fn(usize) -> AnyPtr>,
}

impl ForeignCopy {
    pub fn of_objects<T: ByteRepr>(pointer: Ptr<T>) -> Self {
        let mut bytes = vec![0; T::byte_size() * rest(&pointer)];
        for (i, bytes) in bytes.chunks_exact_mut(T::byte_size()).enumerate() {
            pointer.offset(i).with(|value| value.to_bytes(bytes));
        }
        Self::new(pointer, bytes, 1)
    }

    // The bytes may be those of any object.
    pub fn of_bytes(pointer: Ptr<u8>) -> Self {
        let bytes = pointer.with_slice(rest(&pointer), <[u8]>::to_vec);
        Self::new(pointer, bytes, align_of::<u128>())
    }

    fn new<T: ByteRepr>(pointer: Ptr<T>, original: Vec<u8>, align: usize) -> Self {
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as usize;
        let size = original.len().next_multiple_of(page);
        let pages = unsafe {
            libc::mmap(
                std::ptr::null_mut(),
                size + page,
                libc::PROT_NONE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        assert!(pages != libc::MAP_FAILED, "no memory for a C function");
        let start = unsafe {
            if size > 0 {
                let error = libc::mprotect(pages, size, libc::PROT_READ | libc::PROT_WRITE);
                assert!(error == 0, "no memory for a C function");
            }
            let start = pages.cast::<u8>();
            start.add(size - original.len().next_multiple_of(align))
        };
        unsafe { start.copy_from_nonoverlapping(original.as_ptr(), original.len()) };
        let objects = pointer.clone();
        Self {
            start,
            pages,
            size_of_pages: size + page,
            original,
            write: Box::new(move |new, old| {
                let size = T::byte_size();
                let elements = new.chunks_exact(size).zip(old.chunks_exact(size));
                for (i, (new, old)) in elements.enumerate() {
                    if new != old {
                        objects.offset(i).write(T::from_bytes(new));
                    }
                }
            }),
            find: Box::new(move |offset| pointer.offset(offset / T::byte_size()).to_any()),
        }
    }

    /// An object of C, which the program can't access, like a locale.
    pub fn of_address(address: usize) -> Self {
        Self {
            start: std::ptr::with_exposed_provenance_mut(address),
            pages: std::ptr::null_mut(),
            size_of_pages: 0,
            original: Vec::new(),
            write: Box::new(|_, _| {}),
            find: Box::new(|_| AnyPtr::default()),
        }
    }

    fn find(&self, address: usize) -> Option<AnyPtr> {
        let offset = address.checked_sub(self.start.addr())?;
        (offset < self.original.len()).then(|| (self.find)(offset))
    }
}

impl Drop for ForeignCopy {
    fn drop(&mut self) {
        if self.size_of_pages == 0 {
            return;
        }
        let bytes = unsafe { std::slice::from_raw_parts(self.start, self.original.len()) };
        if bytes != self.original {
            (self.write)(bytes, &self.original);
        }
        unsafe { libc::munmap(self.pages, self.size_of_pages) };
    }
}

// Returns the error that the function sets, or 0.
pub(crate) fn errno_of<R>(call: impl FnOnce() -> R) -> (R, i32) {
    let errno = unsafe { cpp2rust_errno_unsafe() };
    unsafe { errno.write(0) };
    let result = call();
    (result, unsafe { errno.read() })
}

// The refcount model has an errno of its own.
pub fn with_foreign_errno<R>(call: impl FnOnce() -> R) -> R {
    let (result, error) = errno_of(call);
    if error != 0 {
        cpp2rust_errno().write(error);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_have_the_changes_of_the_function() {
        let numbers = Ptr::alloc_array(vec![1u16, 2, 3, 4].into_boxed_slice());
        foreign_function!(next = nrand48(state: Ptr<u16>) -> i64);
        next(numbers.offset(1));
        assert_eq!(numbers.read(), 1);
        let new: Vec<u16> = (1..4).map(|i| numbers.offset(i).read()).collect();
        assert_ne!(new, [2, 3, 4]);
        numbers.delete();
    }

    #[test]
    fn results_are_in_the_arguments() {
        let string = Ptr::<i8>::alloc_c_str(b"a-b");
        foreign_function!(
            find_last = rindex(string: Ptr<i8>[ForeignExtent::String], c: i32) -> Ptr<i8>
        );
        assert!(find_last(string.clone(), i32::from(b'-')) == string.offset(1));
        assert!(find_last(string.clone(), i32::from(b'x')).is_null());
        string.delete();
    }
}
