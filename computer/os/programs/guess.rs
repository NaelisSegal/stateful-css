use os::*;

// Guess a number from 1 to 100.
fn main() {
    let secret = random(100) + 1;
    let mut tries = 0u16;
    loop {
        print("Your guess? ");
        let guess = read_number();
        tries += 1;
        if guess == secret {
            break;
        }
        if guess < secret {
            print("Higher\n");
        } else {
            print("Lower\n");
        }
    }
    print("Yes! Tries: ");
    number(tries);
}
