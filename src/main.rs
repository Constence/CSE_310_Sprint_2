use std::collections::HashSet;
use std::io::{self, Write};

fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().unwrap();
}

fn pause() {
    let mut temp = String::new();
    println!("\nPress Enter to continue...");
    io::stdin().read_line(&mut temp).unwrap();
}

#[derive(Clone)]
struct GameNode {
    word: String,
    guessed_letters: HashSet<char>,
    wrong_guesses: u32,
    max_wrong: u32,
    children: Vec<Box<GameNode>>,
}

impl GameNode {
    fn new(word: String, max_wrong: u32) -> Self {
        GameNode {
            word: word.to_uppercase(),
            guessed_letters: HashSet::new(),
            wrong_guesses: 0,
            max_wrong,
            children: Vec::new(),
        }
    }

    fn get_display_word(&self) -> String {
        self.word
            .chars()
            .map(|c| {
                if self.guessed_letters.contains(&c) {
                    c.to_string()
                } else {
                    "_".to_string()
                }
            })
            .collect::<Vec<String>>()
            .join(" ")
    }

    fn is_won(&self) -> bool {
        self.word
            .chars()
            .all(|c| self.guessed_letters.contains(&c))
    }

    fn is_lost(&self) -> bool {
        self.wrong_guesses >= self.max_wrong
    }

    fn make_guess(&mut self, guess: char) -> bool {
        let guess_upper = guess.to_uppercase().next().unwrap();

        if self.guessed_letters.contains(&guess_upper) {
            return false;
        }

        self.guessed_letters.insert(guess_upper);

        if self.word.contains(guess_upper) {
            true
        } else {
            self.wrong_guesses += 1;
            false
        }
    }

    fn create_child_from_guess(&self, guess: char) -> GameNode {
        let mut child = self.clone();
        child.make_guess(guess);
        child.children.clear();
        child
    }

    fn get_remaining_letters(&self) -> String {
        ('A'..='Z')
            .filter(|c| !self.guessed_letters.contains(c))
            .collect()
    }
}

fn draw_hangman(wrong_guesses: u32) {
    let stages = [
        "  +---+\n  |   |\n      |\n      |\n      |\n      |\n=========",
        "  +---+\n  |   |\n  O   |\n      |\n      |\n      |\n=========",
        "  +---+\n  |   |\n  O   |\n  |   |\n      |\n      |\n=========",
        "  +---+\n  |   |\n  O   |\n /|   |\n      |\n      |\n=========",
        "  +---+\n  |   |\n  O   |\n /|\\  |\n      |\n      |\n=========",
        "  +---+\n  |   |\n  O   |\n /|\\  |\n /    |\n      |\n=========",
        "  +---+\n  |   |\n  O   |\n /|\\  |\n / \\  |\n      |\n=========",
    ];

    println!("{}", stages[wrong_guesses.min(6) as usize]);
}

fn display_game_state(node: &GameNode) {
    println!("{}", "=".repeat(50));
    draw_hangman(node.wrong_guesses);
    println!("\nWord: {}", node.get_display_word());
    println!("Wrong Guesses: {}/{}", node.wrong_guesses, node.max_wrong);
    println!("Letters Left: {}", node.get_remaining_letters());
    println!("{}", "=".repeat(50));
}

fn play_game(mut current_node: GameNode) {
    loop {
        clear_screen();

        println!("Welcome to Hangman with Tree-Based Game State!");
        println!("Each guess creates a new branch in the game tree.\n");

        display_game_state(&current_node);

        if current_node.is_won() {
            println!("You Won! The word was: {}", current_node.word);
            break;
        }

        if current_node.is_lost() {
            println!("Game Over! The word was: {}", current_node.word);
            break;
        }

        print!("Guess a letter: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let guess = input.trim().chars().next();

        match guess {
            Some(c) if c.is_alphabetic() => {
                let guess_upper = c.to_uppercase().next().unwrap();

                if current_node.guessed_letters.contains(&guess_upper) {
                    println!("You already guessed that letter!");
                    pause();
                    continue;
                }

                let mut new_node = current_node.create_child_from_guess(c);
                new_node.children.push(Box::new(current_node));
                current_node = new_node;
            }
            _ => {
                println!("Please enter a valid letter!");
                pause();
            }
        }
    }
}

fn get_word() -> String {
    let words = vec![
        "RUST",
        "PROGRAMMING",
        "COMPUTER",
        "ALGORITHM",
        "HANGMAN",
        "BINARY",
        "RECURSION",
        "FUNCTION",
        "VARIABLE",
        "DEBUGGING",
        "TERMINAL",
        "DATABASE",
        "NETWORK",
        "SECURITY",
    ];

    use std::time::{SystemTime, UNIX_EPOCH};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos();

    let idx = (nanos as usize) % words.len();
    words[idx].to_string()
}

fn main() {
    loop {
        let word = get_word();
        let game_node = GameNode::new(word, 6);
        play_game(game_node);

        print!("\nPlay again? (y/n): ");
        io::stdout().flush().unwrap();

        let mut response = String::new();
        io::stdin()
            .read_line(&mut response)
            .expect("Failed to read input");

        if response.trim().to_lowercase() != "y" {
            println!("Thanks for playing!");
            break;
        }
    }
}