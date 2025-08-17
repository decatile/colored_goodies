use colored_goodies::*;

// Entry point of the example program.
fn main() {
    // Define some variables to use in formatting.
    let a = "alpha";
    let b = "beta";
    let e = "epsilon";
    let t = "teta";

    // Standard println usage with variables and positional/named arguments.
    println!("{a} {b} {} {e} {t} {o}", "gamma", o = "omega");

    // -------------------------------------------------------------------------
    // Feature differences overview for `colored_goodies`:
    //
    // - 'comptime':
    //     * Macros are evaluated only at compile-time.
    //     * You cannot check environment variables (like 'NO_COLOR') or change behavior at runtime.
    //
    // - 'runtime':
    //     * Macros expand format strings into named arguments.
    //     * These arguments use 'if' conditions to check if
    //         colored::control::SHOULD_COLORIZE.should_colorize() is true.
    //     * When colorization is enabled, ANSI color sequences are emitted, so you'll see colors.
    //
    // - 'nocolor' (also enables 'colored/no-color'):
    //     * Macros expand into plain Rust macros.
    //     * All color curly braces are removed, so no color codes are emitted.
    // -------------------------------------------------------------------------

    // -------------------------------------------------------------------------
    // Format string structure for colored_goodies:
    //
    //   {c.[foreground].[background].[style]}
    //
    // - foreground/background: can be a color tag or a hex code.
    // - style: can be a tag or a code (like 'bold').
    // - All sections in brackets are optional.
    // - No trailing dots are allowed (e.g., `{c.red.}` is invalid).
    // -------------------------------------------------------------------------

    println_colored!(
        // Example:
        //   {a}             : normal variable
        //   {c.ff0000}{b}   : 'b' in red (hex) foreground
        //   {}              : positional argument
        //   {c.red}{e}      : 'e' in red (named color)
        //   {c...bold} {t}  : 't' in bold
        //   {c.}            : reset to default style
        //   {o}             : named argument
        "{a} {c.ff0000}{b} {} {c.red}{e}{c...bold} {t}{c.} {o}",
        "gamma",
        o = "omega"
    );

    println_colored!(
        // You can use '!' to mean 'bright' (e.g., '!yellow' means bright yellow).
        // This library replaces '!' with 'bright ' and applies the color.
        "Not hello. {c..!yellow}Hel{c..yellow}lo!"
    );

    // With the 'bright' feature enabled, 'yellow' means the same as '!yellow'.
    if cfg!(feature = "bright") {
        println_colored!("Me {c.yellow}bright{c.}!");
    } else {
        println_colored!("Me {c.yellow}normal{c.}!");
    }
}
