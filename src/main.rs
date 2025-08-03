use std::io;

fn main() {
    println!("Simple Calculator");
    println!("Enter calculations like: 5 + 3");
    println!("Supported operations: +,-,*,/");
    println!("Type 'quit' to exit\n");
    
    loop{
		println!("Enter your calculation:");
		
		let mut input = String::new();
		io::stdin()
			.read_line(&mut input)
			.expect("Failed to read line");
			
		let input = input.trim();
		
		if input.to_lowercase() == "quit" {
			println!("Goodbye!");
			break;
			}
		
		
		match calculate(input) {
			Ok(result) => println!("Result: {}\n",result),
			Err(error) => println!("Error: {}\n",error),
		}
	}
}

fn calculate(input: &str)-> Result<f64, String>{
	let parts: Vec<&str> = input.split_whitespace().collect();
	
	if parts.len() != 3{
		return Err("Please enter in format: number operator number".to_string());
	}
	
	let num1= parts[0].parse::<f64>()
		.map_err(|_| format!("'{}' is not a valid number",parts[2]))?;
		
	let operator = parts[1];
	
	let num2 = parts[2].parse::<f64>()
		.map_err(|_| format!("'{}' is not a valid number", parts[2]))?;
		
	match operator {
		"+" => Ok(num1 + num2),
		"-" => Ok(num1 - num2),
		"*" => Ok(num1 * num2),
		"/" => {
			if num2 == 0.0{
				Err("Cannot divide by zero".to_string())
			}else{
				Ok(num1/ num2)
			}
		},
		_ => Err(format!("'{}' is not a supported operator", operator)),
	}
}
