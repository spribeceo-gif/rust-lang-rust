//! Regression test for https://github.com/rust-lang/rust/issues/43988

#![feature(stmt_expr_attributes)]

fn main() {
    #[inline]
    let _a = 4;
    //~^^ ERROR `#[inline]` attribute cannot be used on statements

    #[inline(XYZ)]
    let _b = 4;
    //~^^ ERROR malformed `inline` attribute input

    #[repr(nothing)]
    let _x = 0;
    //~^^ ERROR malformed `repr` attribute input

    #[repr(something_not_real)]
    loop {
        ()
    }
    //~^^^^ ERROR malformed `repr` attribute input

    #[repr]
    let _y = "123";
    //~^^ ERROR malformed `repr` attribute input

    fn foo() {}

    #[inline(ABC)]
    foo();
    //~^^ ERROR malformed `inline` attribute input

    let _z = #[repr]
    1;
    //~^^ ERROR malformed `repr` attribute input
}
