use clap::Parser;
#[derive(Parser)]
#[command(
    version,
    about = "Tests the Truth Value of a String",
    after_help = "Example  pybool 0"
)]
struct Cli {
    #[arg(required=true,num_args=1,allow_negative_numbers=true,value_names=["TEXT"],action=clap::ArgAction::Set)]
    values: Vec<String>,
}

fn evaluate(a: &[String]) -> Result<String, String> {
    if a.len() != 1 {
        return Err("Expected TEXT".into());
    }
    let s = a[0].as_str();
    let result = if s.is_empty() { "False" } else { "True" };
    Ok(result.to_string())
}
fn main() {
    let cli = Cli::parse();
    match evaluate(&cli.values) {
        Ok(out) => println!("{out}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(evaluate(&["0".to_owned()]).unwrap(), "True");
    }
    #[test]
    fn second_case() {
        assert_eq!(evaluate(&["".to_owned()]).unwrap(), "False");
    }
    #[test]
    fn missing_input() {
        assert!(evaluate(&[]).is_err());
    }
}
