use colored_macro::*;

fn main() {
    let a = "alpha";
    let b = "beta";
    let e = "epsilon";
    let t = "teta";
    println!("{a} {b} {} {e} {t} {o}", "gamma", o = "omega");

    // Note:
    // You can try this with 'no-color' feature enabled.
    // As macros evaluate at compile-time, there's no way
    // to react on 'NO_COLOR' or other environment variables.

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
}
