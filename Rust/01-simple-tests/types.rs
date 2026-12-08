
fn main() {
	let i : i32 = 42;
	// let i = 42i32;

	let tab = [0, 1, 2];

	let mut string = String::new();
	let mut static_string = "";

	let mut list = Vec::new();
	let mut static_list = [];

	list.push(69);
	list.push(23);
	list.push(25);
	list.push(8);
	list.push(33);
	list.push(12);
	list.push(4);
	list.push(9);

	let mut it = 0;

	it += 1;
	it += 1;

	println!("Basics");
	println!("{}, {}", i, it);
	println!("Array and Lists? (vectors)");
	println!("{:?}, {:?}", tab, list);
	println!("Slices: {:?}", &list[3..7]);

	let age = 42;
	let is_ok = true;

	println!("===|conditions and loops|===");
	if age > 18 && (age >=30 || age <= 50) && is_ok {
		println!("age is ok");
	}

	let hello_string = "bonjourz";
	match hello_string {
		"hello" => println!("english"),
		"ciao" => {
			println!("italiano")
		}
		"bonjour" => println!("français"),
		x @ _ => println!("ERROR: unknown language for string: {}", x)
	}


}

