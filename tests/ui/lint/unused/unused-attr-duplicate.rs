// Tests for repeating attribute warnings.
//@ aux-build:lint_unused_extern_crate.rs
//@ compile-flags:--test
// Not tested due to extra requirements:
// - panic_handler: needs extra setup
// - target_feature: platform-specific
// - link_section: platform-specific
// - proc_macro, proc_macro_derive, proc_macro_attribute: needs to be a
//   proc-macro, and have special handling for mixing.
// - unstable attributes (not going to bother)
// - no_main: extra setup
#![deny(unused_attributes)] //~ NOTE the lint level is defined here
#![crate_name = "unused_attr_duplicate"] //~ NOTE attribute also specified here
//~| NOTE attribute also specified here
#![crate_name = "unused_attr_duplicate2"]
//~^ ERROR unused attribute
//~| WARN this was previously accepted
//~| ERROR unused attribute
//~| WARN this was previously accepted
//~| NOTE duplicate diagnostic emitted due to `-Z deduplicate-diagnostics=no`
// FIXME(jdonszelmann) this error is given twice now. I'll look at this in the future
#![recursion_limit = "128"] //~ NOTE attribute also specified here
#![recursion_limit = "256"] //~ ERROR unused attribute
//~^ WARN this was previously accepted
#![type_length_limit = "1048576"] //~ NOTE attribute also specified here
#![type_length_limit = "1"] //~ ERROR unused attribute
//~^ WARN this was previously accepted
#![no_std] //~ NOTE attribute also specified here
#![no_std] //~ ERROR unused attribute
#![no_implicit_prelude] //~ NOTE attribute also specified here
#![no_implicit_prelude] //~ ERROR unused attribute
#![windows_subsystem = "console"] //~ NOTE attribute also specified here
#![windows_subsystem = "windows"] //~ ERROR unused attribute
//~^ WARN this was previously accepted
#![no_builtins] //~ NOTE attribute also specified here
#![no_builtins] //~ ERROR unused attribute

#[no_link] //~ NOTE attribute also specified here
#[no_link] //~ ERROR unused attribute
extern crate lint_unused_extern_crate;

#[macro_use] //~ NOTE attribute also specified here
#[macro_use] //~ ERROR unused attribute
pub mod m {
    #[macro_export] //~ NOTE attribute also specified here
    #[macro_export] //~ ERROR unused attribute
    macro_rules! foo {
        () => {};
    }
}

#[path = "auxiliary/lint_unused_extern_crate.rs"] //~ NOTE attribute also specified here
#[path = "bar.rs"] //~ ERROR unused attribute
//~^ WARN this was previously accepted
pub mod from_path;

#[test]
#[ignore] //~ NOTE attribute also specified here
#[ignore = "some text"] //~ ERROR unused attribute
#[should_panic] //~ NOTE attribute also specified here
#[should_panic(expected = "values don't match")] //~ ERROR unused attribute
//~^ WARN this was previously accepted
fn t1() {}

#[must_use] //~ NOTE attribute also specified here
#[must_use = "some message"]
//~^ ERROR unused attribute
//~| WARN this was previously accepted
// No warnings for #[repr], would require more logic.
#[repr(C)]
#[repr(C)]
#[non_exhaustive] //~ NOTE attribute also specified here
#[non_exhaustive] //~ ERROR unused attribute
pub struct X;

trait Trait {}

#[automatically_derived] //~ NOTE attribute also specified here
#[automatically_derived] //~ ERROR unused attribute
impl Trait for X {}

#[inline(always)] //~ NOTE attribute also specified here
#[inline(never)] //~ ERROR unused attribute
#[cold] //~ NOTE attribute also specified here
#[cold] //~ ERROR unused attribute
#[track_caller] //~ NOTE attribute also specified here
#[track_caller] //~ ERROR unused attribute
pub fn xyz() {}

// No warnings for #[link], would require more logic.
#[link(name = "rust_test_helpers", kind = "static")]
#[link(name = "rust_test_helpers", kind = "static")]
extern "C" {
    #[link_name = "this_does_not_exist"] //~ NOTE attribute also specified here
    #[link_name = "rust_dbg_extern_identity_u32"] //~ ERROR unused attribute
    //~^ WARN this was previously accepted
    pub fn name_in_rust(v: u32) -> u32;
}

#[export_name = "exported_symbol_name"] //~ NOTE attribute also specified here
#[export_name = "exported_symbol_name2"] //~ ERROR unused attribute
//~^ WARN this was previously accepted
pub fn export_test() {}

#[no_mangle] //~ NOTE attribute also specified here
#[no_mangle] //~ ERROR unused attribute
pub fn no_mangle_test() {}

#[used] //~ NOTE attribute also specified here
#[used] //~ ERROR unused attribute
static FOO: u32 = 0;

#[link_section = "__TEXT,__text"] //~ NOTE attribute also specified here
#[link_section = "__DATA,__mod_init_func"]
//~^ ERROR unused attribute
//~| WARN this was previously accepted
pub extern "C" fn example() {}

fn main() {}
