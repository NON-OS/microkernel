// NONOS Operating System (AGPL-3.0-or-later)
//! JSON.stringify of a number writes text that reads back as the very value
//! the script holds, whole or not, small or past 2^63, and a whole number
//! as its plain digits.

use crate::browser::dom;
use crate::browser::js::ast::Expr;
use crate::browser::js::value::Value;
use crate::{run, set_n};

fn stringify(n: f64) -> String {
    let json = Box::new(Expr::Ident("JSON".into()));
    let callee = Expr::Member(json, "stringify".into());
    let mut d = dom::parse(b"<p></p>");
    match run(&mut d, vec![set_n(Expr::Call(Box::new(callee), vec![Expr::Num(n)]))]) {
        Value::Str(s) => (*s).clone(),
        other => panic!("JSON.stringify({n}) gave {}", matches!(other, Value::Undef)),
    }
}

#[test]
fn a_number_is_written_as_the_value_it_holds() {
    let big = 2f64.powi(63);
    for n in [0.0, -1.0, 42.0, 9007199254740991.0, 2f64.powi(53), big, 1e21, 0.1, -2.5e-7, f64::MAX]
    {
        let text = stringify(n);
        assert_eq!(text.parse::<f64>().ok(), Some(n), "{n} written as {text}");
    }
    assert_eq!(stringify(42.0), "42");
    assert_eq!(stringify(-0.0), "0");
}
