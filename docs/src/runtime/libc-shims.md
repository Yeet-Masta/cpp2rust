# libc Shims

libc structs hold raw pointers, which are incompatible with the refcounted
pointers the refcount model uses, so a libc struct cannot be used directly. The
shim modules therefore define Rust counterparts for the libc types translated
programs use. A shim struct mirrors its C struct member by member, like a
translated struct: fields are stored inline, arrays included (see
[Boxing](../codegen/types/boxing.md)). A shim converts to or from the underlying
libc or nix type at the call boundary.

`Stat` is a typical shim:

```rust
#[derive(Clone, Default, Record)]
pub struct Stat {
    #[offset(offset_of!(::libc::stat, st_dev))]
    pub st_dev: u64,
    #[offset(offset_of!(::libc::stat, st_ino))]
    pub st_ino: u64,
    // ...
    #[offset(offset_of!(::libc::stat, st_size))]
    pub st_size: i64,
}

impl Stat {
    pub fn from_libc(s: &::libc::stat) -> Self { /* ... */ }
}
```

A `stat` call in the source program becomes a `nix::sys::stat::stat` call. On
success nix returns a raw `libc::stat`, so the result goes through
`Stat::from_libc` before it is written into the translated struct.

Like translated structs, shims derive `Record`, so that pointers to their fields
can be taken (see [Pointers to fields](./rc.md#pointers-to-fields)). The offsets
of the fields are those of the libc struct, given by `offset_of!`, and their
`ByteRepr` gives the size of the libc struct, which locates the fields of the
elements of an array of shims, like an array of `pollfd`. The `sockaddr` family,
whose byte representation has a layout of its own, uses the offsets of that
layout.

## The modules

Each shim lives next to the rules that use it, as `rules/<dir>/shim.rs`. The
libcc2rs build script finds every such file and includes it as a module of the
crate, re-exported at the crate root, so a shim refers to other runtime items
through `crate::` and translated code reaches it as `libcc2rs::Stat`.

| Rule dir  | C types                                                                                                                 |
| --------- | ----------------------------------------------------------------------------------------------------------------------- |
| `stdio`   | `FILE` (`CFile`)                                                                                                        |
| `dirent`  | `struct dirent`, `DIR` (`Dirent`, `CDir`)                                                                               |
| `select`  | `fd_set` (`CFdSet`)                                                                                                     |
| `ifaddrs` | `struct ifaddrs` (`Ifaddrs`)                                                                                            |
| `ip`      | `struct in_addr`, `struct in6_addr` (`InAddr`, `In6Addr`)                                                               |
| `netdb`   | `struct addrinfo`, `struct hostent`, `struct servent`, `struct protoent` (`Addrinfo`, `Hostent`, `Servent`, `Protoent`) |
| `poll`    | `struct pollfd` (`Pollfd`)                                                                                              |
| `ftw`     | `struct FTW` (`Ftw`)                                                                                                    |
| `glob`    | `glob_t` (`Glob`)                                                                                                       |
| `grp`     | `struct group` (`Group`)                                                                                                |
| `regex`   | `regex_t`, `regmatch_t` (`Regex`, `Regmatch`)                                                                           |
| `search`  | `ENTRY` (`TableEntry`)                                                                                                  |
| `pwd`     | `struct passwd` (`Passwd`)                                                                                              |
| `socket`  | the `sockaddr` family (`Sockaddr`, `SockaddrIn`, `SockaddrIn6`, `SockaddrUn`, `SockaddrStorage`)                        |
| `stat`    | `struct stat` (`Stat`)                                                                                                  |
| `termios` | `struct termios`, `struct winsize` (`Termios`, `Winsize`)                                                               |
| `time`    | `struct tm`, `struct timeval`, `struct timespec` (`Tm`, `Timeval`, `Timespec`)                                          |

Most shims are plain data plus conversions like `Stat`. `CFile` carries the
stdio stream logic (see [I/O and Formatting](./io.md)), and the `time` shims
convert through the `jiff` crate. `CFdSet` and the `sockaddr` family need more
than a field-by-field mirror and are described in their own sections below.

Each shim file also gives the raw `libc` struct it mirrors an empty `ByteRepr`
impl (`impl ByteRepr for ::libc::stat {}`), whose methods panic. These exist so
that the generated `ByteRepr` implementation of a translated struct with a libc
struct member still compiles; reinterpreting such a struct is not supported at
present.

## Functions without a rule

A function of a system header of C that has no rule is called directly, with
`foreign_function!` or `foreign_function_unsafe!` of `libcc2rs/src/foreign.rs`,
which declare it. The enums of C are integers there. In the unsafe model the
parameters and the result may be scalars, structs, and pointers to them.

The program has one such definition per function, as in
`foreign_function!(getpid_foreign = getpid() -> i32)`, so the pointers to a
function are equal.

The structs that have no rule, like `struct rusage`, are translated like those
of the program, which have the same layout. `CollectForeignRecords`, in
`cpp2rust/converter/foreign_records.cpp`, finds the ones that the program uses.

In the refcount model a pointer may only be

- one to numbers or characters;
- one to structs without pointers in them, like `struct rusage`;
- a `void *` that a size follows, as it is a buffer.

`foreign_function!` gives the function a copy of the array, from the pointer to
its end, and writes back what the function changes. The copy ends where a page
that can't be accessed starts. Hence, if the function goes past the end of the
array, the program stops with a segmentation fault, and no other object changes.
If the function returns a `char *`, it is a pointer to the same place of the
argument, or else to a copy of the string.

The rest needs rules: the functions that call a function of the program or keep
a pointer, and in the refcount model those with variadic arguments and those of
threads, which have identifiers of the runtime. The unsafe model passes the
variadic arguments on to C. `ConverterRefCount::IsForeignFunction` has the names
of the functions that the types don't tell apart.

In the refcount model the other threads run during the call, as it may block.

Before the rules are looked up, `ResolveFunctionAliases`, in
`cpp2rust/converter/function_aliases.cpp`, replaces a function that only has
another name by the one that it is: `fopen64` by `fopen`, `sinf64` by `sin`,
`feof_unlocked` by `feof`. As a `long double` is an `f64`, the function for it
that has no rule is the one for a `double`: `j0l` calls `j0`.

The variables of the C library, like `timezone` and `in6addr_any`, have rules in
`rules/variables`. `cpp2rust/compat/cpp2rust_variables.h` declares a function
for each, that returns its address, and the program is translated as if it
called that one.

Some functions can't do in the refcount model what they do in C:

- `syscall` only takes integers and buffers;
- `dlopen` fails, with a message that `dlerror` returns, as the functions of a
  library have the types of C;
- `backtrace` finds no frames;
- `getcontext` returns only once, unless `makecontext` made the context;
- a handler doesn't run on the stack of `sigaltstack`.

The functions that read or change the memory of a process, like `ptrace`,
`process_vm_readv`, `shmat`, `sbrk` and `clone`, have no translation there.

The structs with pointers in them, like `struct msghdr`, `struct sigevent`, and
`struct aiocb`, are translated too, but no function of C can use them then. The
headers in `cpp2rust/library` that replace `<sys/socket.h>`, `<aio.h>`,
`<spawn.h>`, `<time.h>`, and others have versions of these functions in C, which
[are translated](../rules/library.md#classes-cpp2rustlibrary) with the program
and pass the members to a rule one by one.

A rule that only `tgt_refcount.rs` has a version of, like those of `<regex.h>`,
isn't used by the unsafe model, which calls the function directly.

## Mappings

The refcount model can't give out the memory of `mmap`. `c_mmap` allocates
memory like `malloc`, and reads the file to it. `msync` and `munmap` write the
pages that the program changed to the file, if the mapping is shared. Hence,
other processes don't see changes earlier, and those of a shared mapping without
a file not at all. `mprotect` has no effect.

## CFdSet

nix has its own `FdSet`, but it is stricter than the C one: it ties the set to
the lifetimes of the descriptors it holds. A C `fd_set` is just a set of
integers that accepts anything; whether the descriptors are valid is only
checked by the `select` call that eventually receives the set. `CFdSet` has the
128 bytes of the `fd_set` of C, which `select` gets a copy of.

## The sockaddr family

C socket code reinterprets one address struct as another: the program fills in a
`struct sockaddr_in`, passes it to `bind` as a `struct sockaddr *`, and casts
back to the concrete type on the way out of `accept`. The address shims keep
this pattern working by implementing [`ByteRepr`](./reinterpret.md) with the
exact byte layout of their C structs: the family in the first two bytes, the
remaining members at their C offsets. A cast in the source program becomes a
[`reinterpret_cast`](./reinterpret.md) on the refcounted pointer, which reads
the struct through that byte layout as the target type, so any member of the
family can be viewed as any other, exactly as in C.

The call boundary works the same way. The functions of `rules/socket/shim.rs`
copy as many bytes as the length says from the pointer to the native address,
and write the bytes of an address that the function returns back, as many as fit
in the buffer of the caller. Hence, addresses of any family can be used, and
those that are too short fail as in C. `Ifaddrs` hands out its addresses as
`Ptr<Sockaddr>` values ready to be reinterpreted.

## Non-uniform fields

Some struct fields are not spelled the same on every platform. `struct stat`
keeps the modification time in a nested `struct timespec`, named `st_mtim` on
Linux and `st_mtimespec` on macOS, while the shim exposes a single `st_mtime`
field. `struct in6_addr` hides its bytes behind the internal `__in6_u` union on
Linux, while the shim exposes `s6_addr`. The shims pick one uniform field, and
the code generator meets them halfway: `replaceNonUniformLibcField` in the
converter rewrites the platform-specific member chain in the source, so
`st.st_mtim.tv_sec` becomes `st.st_mtime` in the translated code.
