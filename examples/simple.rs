use colored_macro::*;

fn main() {
    let a = "alpha";
    let b = "beta";
    let e = "epsilon";
    let t = "teta";
    println!("{a} {b} {} {e} {t} {o}", "gamma", o = "omega");
    println_colored!(
        // hex fg          blue bg    reset all
        //   |                |           |
        "{a} {c.ff0000}{b} {} {c..blue}{e}{c.} {t} {o}",
        "gamma",
        o = "omega"
    );
    println_colored!(
        // here this library replaces '!' with 'bright ' and converts into color
        //              |
        "Not hello. {c..!yellow}Hel{c..yellow}lo!"
    );
}
