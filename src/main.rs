use std::io;
use rand::Rng;
use std::process;

fn main() {
    println!("Hello, this is math trainer game, where you have to solve basic arithmetic questions as fast as possible (don't guess)!");
    println!("Default multiplication 2-12");
    println!("`h` for help");

    // start num
    let mut s_num: i32 = 2; // why it is mut here because it would be able to be changed in the future...
    // end num
    let mut e_num: i32 = 12; // it is the same too
    // operator
    let mut op: Operator = Operator::Mul;

    // the main loop
    //'main_loop: loop {..}
    loop {
        let mut v1: i32 = rand::thread_rng().gen_range(s_num..=e_num);
        let mut v2: i32 = rand::thread_rng().gen_range(s_num..=e_num);
        let c_answer: i32 = op.apply(v1, v2); // correct answer

        // show the current setting
        print_setting(s_num, e_num, &op);

        // show the question
        print_question(v1, v2, &op);

        // loop the checking answer
        //'answering: loop {..}
        loop {

            // make a mutable input var and reset it to string new
            let mut answer = String::new();

            // print '>' and flush
            print!("> ");
            io::Write::flush(&mut io::stdout()).unwrap();

            // read input and put it to input var
            io::stdin()
                .read_line(&mut answer)
                .expect("Failed to read line");

            // TODO: check if the answer is num or not using the function (the todo at the bottom), if not it will check the and do based on the
            // answer, eg. if the answer is "q", it would quit. (in progress...)
            let check_answer: String = check_answer(&mut answer, &mut s_num, &mut e_num, &mut op, &mut v1, &mut v2);

            // TODO: (opt) use an enum to for the check_answer return and check here (maybe use new function like example below)
            // fn check_enum() {}
            // enum answer_type {Num(i32), Comm(String), Skip,}

            if check_answer == "s" {
                println!("Skipped. ({c_answer})");
                break
            }
            // check if the answer is num, if num parse it and put num to answer
            let answer: i32 = match answer.trim().parse() {
                Ok(num) => num,
                Err(_) => continue,
            };

            // just to be sure...
            println!("You inserted: {answer}");

            // check if the answer correct
            if answer == c_answer {
                println!("Correct!");
                break;
            }
            else {
                println!("Wrong.");
            }

            // TODO if possible, check it by using match below, but it is error (not work as expected
            // to be)
            //match answer {
            //    c_answer => {
            //        println!("Correct!");
            //        break;
            //    }
            //    _ => println!("Wrong."),
            //};
        }
        // println!("check loop ends here...");
    }
    // println!("Main loop ends here...");
}

enum Operator {
    Add,
    Sub,
    Mul,
}

impl Operator {
    fn apply (&self, a: i32, b: i32) -> i32 {
        match self {
            Operator::Add => a + b,
            Operator::Sub => a - b,
            Operator::Mul => a * b,
        }
    }
    fn symbol (&self) -> char {
        match self {
            Operator::Add => '+',
            Operator::Sub => '-',
            Operator::Mul => '*',
        }
    }
}

// TODO: (opt) add a messege caller/printer/echoer (maybe func) where it said like usual ("Wrong.", "Correct!",
// "Skipped. (x)") but with a guy like (e.g. "tutor: Correct!")

fn print_question(n1: i32, n2: i32, op: &Operator) {
    println!("{n1} {} {n2}", op.symbol());
}

fn print_setting(s_num: i32, e_num: i32, op: &Operator) {
    println!("\
setting: 
  s_num : {s_num}
  e_num : {e_num}
  op    : {}", op.symbol());
}

fn print_help() {
    // TODO: (opt) Add long and short option
    println!("\
commands:
  h, help            - help (show this message)
  q, quit            - quit
  c <s/e/o> <NUM/OP> - change [s]tart (random from) NUM or [e]nd (random to) NUM,
                       change [o]perator to OP (+,-,*,)
  s, skip            - skip question
  i <s/q>            - show current [s]etting or [q]uestion");
}

// TODO: make a new function or menu to change the operator and the s_num and e_num. (in progress...)
// make a change menu isn't done yet, where we just type `c`.
// for now, not using enum, use the result of this func (String) then check in the main func.
fn check_answer(string: &mut str, s_num: &mut i32, e_num: &mut i32, op: &mut Operator, n1: &mut i32, n2: &mut i32) -> String {
    let lowered = string.to_ascii_lowercase(); // use ascii because it only lower a-z
    let split_string: Vec<&str> = lowered.split_whitespace().collect();
    //println!("{:?}", split_string);

    let mut i = 0;
    while i < split_string.len() {
        match split_string[i] {
            "q" | "quit" | "exit" => {
                process::exit(0);
                // i += 1; unreachable...
            }
            "h" | "help" => {
                print_help();
                i += 1;
            }
            "c" | "change" => {
                match split_string.get(i+1) {
                    Some(&"s") | Some(&"start") => {
                        if let Some(n) = split_string.get(i+2)
                            && let Ok(nn) = n.parse::<i32>() {
                                if nn <= *e_num {
                                    *s_num = nn;
                                } else {
                                    println!("Start value cannot be bigger! (e_num: {})", e_num);
                                    *s_num = *e_num;
                                    *e_num = nn;
                                    println!("Swapped. (s: {}, e: {})", s_num, e_num);
                                }
                                i += 3;
                        }
                    },
                    Some(&"e") | Some(&"end") => {
                        if let Some(n) = split_string.get(i+2)
                            && let Ok(nn) = n.parse::<i32>() {
                                if nn >= *s_num {
                                    *e_num = nn;
                                } else {
                                    println!("End value cannot be smaller! (s_num: {})", s_num);
                                    *e_num = *s_num;
                                    *s_num = nn;
                                    println!("Swapped. (s: {}, e: {})", s_num, e_num);
                                }
                                i += 3;
                        }
                    },
                    Some(&"o") | Some(&"op") | Some(&"operator") => {
                        if let Some(o) = split_string.get(i+2) {
                            // idk is it better to to deref the `o` or double reference in the arm
                            match *o {
                                "+" | "add" | "addition" => {
                                    *op = Operator::Add;
                                    i += 3;
                                }
                                "-" | "minus" | "sub" | "subtraction" => {
                                    *op = Operator::Sub;
                                    i += 3;
                                }
                                "*" | "mul" | "multiplication"=> {
                                    *op = Operator::Mul;
                                    i += 3;
                                }
                                _ => i += 2,
                            }
                        }
                    },
                    _ => i += 1,
                }
            }
            "s" | "skip" => {
                return "s".to_owned();
            }
            "i" | "info" => {
                if let Some(c) = split_string.get(i+1) {
                    match *c {
                        "s" | "setting" => {
                            print_setting(*s_num, *e_num, op);
                            i += 2;
                        }
                        "q" | "question" => {
                            print_question(*n1, *n2, op);
                            i += 2;
                        }
                        _ => i += 1,
                    }
                }
            }
            _ => i += 1,
        }
    }
    "".to_owned()
}
