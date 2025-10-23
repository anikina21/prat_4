use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "./grammar.pest"]
pub struct Grammar;

fn main() -> anyhow::Result<()> {
    let a = Grammar::parse(Rule::file, "-123.456,-15\n")?;
    println!("{:?}", a);

    Ok(())
}
