# colored_goodies

**colored_goodies** is a Rust library for ergonomic and expressive colored terminal output, inspired by format macros and enhanced with compile-time and runtime color support.

## Features

- Color your terminal output with easy-to-use macros.
- Supports compile-time (`comptime`), runtime (`runtime`), and no-color (`nocolor`) feature toggles.
- Flexible and readable color syntax, including hex, named colors, and styles.
- Integration with the [`colored`](https://crates.io/crates/colored) crate.

## Example

```rust
use colored_goodies::*;

fn main() {
    let a = "alpha";
    let b = "beta";
    let e = "epsilon";
    let t = "teta";
    println!("{a} {b} {} {e} {t} {o}", "gamma", o = "omega");

    // Compile-time, runtime, and nocolor features explained:
    // - 'comptime': Macros evaluate at compile time; no runtime color control.
    // - 'runtime': Macros expand to include runtime checks for color output.
    // - 'nocolor': Expands macros to plain output, stripping color codes.

    // Format structure:
    //   spec -> {c.[color].[color].[style]}
    //   color -> tag | hex
    //   style -> tag | code

    println_colored!(
        // hex fg          blue bg     bold         reset
        //   |                |         |             |
        "{a} {c.ff0000}{b} {} {c.red}{e}{c...bold} {t}{c.} {o}",
        "gamma",
        o = "omega"
    );

    println_colored!(
        // '!' is replaced with 'bright ', so '!yellow' becomes bright yellow
        "Not hello. {c..!yellow}Hel{c..yellow}lo!"
    );

    // With feature 'bright' enabled, 'yellow' is equal to '!yellow'.
    if cfg!(feature = "bright") {
        println_colored!("Me {c.yellow}bright{c.}!");
    } else {
        println_colored!("Me {c.yellow}normal{c.}!");
    }
}
```

## Format Syntax

- Use `{c.<color>.<bg_color>.<style>}` for colored output.
- Colors can be hex (`ff0000`), named (`red`), or styles (`bold`).
- No trailing dots in specifiers.
- The macro expands to colored or plain output depending on the enabled feature.

## Features

- **comptime**: Compile-time expansion. No runtime color control.
- **runtime**: Runtime color check using `colored::control::SHOULD_COLORIZE.should_colorize()`.
- **nocolor**: Output is always plain text. Also enables `colored/no-color`.

## Acknowledgements

**colored_goodies** exists thanks to the [`colored`](https://crates.io/crates/colored) crate. This library is essentially a collection of procedural macros designed to enrich developer experience by making colored output more expressive and ergonomic.

While the goal is to rely fully on `colored`'s formatting capabilities, some private functions in `colored` required us to implement our own equivalents.

## License

MIT

## Additional examples

See [`examples/simple.rs`](main/examples/simple.rs) for a full demonstration.
