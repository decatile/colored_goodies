use colored_goodies::*;

fn main() {
    let a = "alpha";
    let b = "beta";
    let e = "epsilon";
    let t = "teta";
    println!("{a} {b} {} {e} {t} {o}", "gamma", o = "omega");

    // Note the difference between 'comptime', 'runtime' and 'nocolor' features:
    //
    // 'comptime':
    //   As macros evaluate at compile-time, there's no way
    //   to react on 'NO_COLOR' or other ways to change behavior at runtime.
    //
    // 'runtime':
    //   Macros expand format strings into named arguments which
    //   represent 'if' condition that checks if
    //   colored::control::SHOULD_COLORIZE.should_colorize() is true.
    //   In that case, color sequences would be emitted and you'd see colors.
    //
    // 'nocolor': (also enables 'colored/no-color')
    //   Macros expand into simple Rust macros, removing any color curly braces.

    println_colored!(
        // hex fg          blue bg       bold         reset
        //   |                |           |             |
        "{a} {c.ff0000}{b} {} {c..blue}{e}{c...bold} {t}{c.} {o}",
        "gamma",
        o = "omega"
    );

    println_colored!(
        // here this library replaces '!' with 'bright ' and converts into color
        //              |
        "Not hello. {c..!yellow}Hel{c..yellow}lo!"
    );

    // With feature 'bright' enabled, 'yellow' is equal to '!yellow'.
    if cfg!(feature = "bright") {
        println_colored!("Me {c.yellow}bright{c.}!");
    } else {
        println_colored!("Me {c.yellow}normal{c.}!");
    }
}
