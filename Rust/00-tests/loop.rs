
fn say(str: &str) {
	let mut i = 0;
	while i < 10000000 {
		i += 1;
	}
	print!("{}", str);
}

fn main() {
	while true {
		say("Merci ! ");
		say("De rien ! ");
	}
}
