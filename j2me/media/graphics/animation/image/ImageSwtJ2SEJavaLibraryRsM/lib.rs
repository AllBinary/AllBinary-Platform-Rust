// Crate root for the generated Rust sources.
// The generated code uses paths such as crate::org::allbinary::string::CommonSeps so build.rs generates the module tree from the Java package directories.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused, unused_mut, static_mut_refs)]

// This crate links the compiled SWT library crate (ALLBINARY_RUST_EXTERN_CRATE, see build.rs) instead of merging its sources.
// The Java runtime of the crate root (JavaStatic, JavaObject, java_into_object, Runnable, Vector, Hashtable, Date, Calendar ...) and
// the java.* runtime modules are the ones of that crate: modules.rs starts with `pub use ::<crate>::*;`, so a Vector or a Runnable
// of this crate is the same Rust type as in the SWT crate (the runtime impls of java/util are on those types).
include!(concat!(env!("OUT_DIR"), "/modules.rs"));
