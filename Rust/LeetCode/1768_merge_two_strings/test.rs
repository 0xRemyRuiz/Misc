
fn merge_alternately(word1: String, word2: String) -> String {
	let l1 = word1.len();
	let l2 = word2.len();
    let mut res = String::with_capacity(l1 + l2);
    for (c1, c2) in word1.chars().zip(word2.chars()) {
        res.push(c1);
        res.push(c2);
    }

    if l1 < l2 {
    	res.push_str(&word2.chars().skip(l1).collect::<String>());
    } else if l2 < l1 {
    	res.push_str(&word1.chars().skip(l2).collect::<String>());
    }
    return res;
}

fn test(w1: &str, w2: &str, target: &str) {
	let res = merge_alternately(w1.to_string(), w2.to_string());
	println!("{} == {} = {}", res, target.to_string(), (res == target).to_string());
}

fn main() {
	test("ac", "bd", "abcd");
	test("ab", "g", "agb");
	test("ab", "", "ab");
	test("abé", "", "abé");
	test("a", "gdgt", "agdgt");
	test("abcde", "gdgt", "agbdcgdte");
	test("abcéde", "gdgt", "agbdcgétde");
}
