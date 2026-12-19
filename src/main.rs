use std::io;
use rand::Rng;

fn main() {
    println!("Hello, this is math trainer game, where you have to solve basic arithmetic questions as fast as possible (don't guess)!");
    println!("default multiplication 2-12");
    let mut s_num: i32 = 2;
    let mut e_num: i32 = 12;

    'main_loop: loop {
        let v1: i32 = rand::thread_rng().gen_range(s_num..=e_num);
        let v2: i32 = rand::thread_rng().gen_range(s_num..=e_num);
        let c_answer: i32 = v1 * v2;

        // show the question
        println!("{v1} * {v2} = ...");

        // loop the checking answer
        'answering: loop {

            // make a mutable input var and reset it to string new
            let mut answer = String::new();

            // read input and put it to input var
            io::stdin()
                .read_line(&mut answer)
                .expect("Failed to read line");

            // TODO: check if the answer is num or not using the function (the todo at the bottom), if not it will check the and do based on the
            // answer, eg. if the answer is "q", it would quit.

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
            //to be)
            //match answer {
            //    c_answer => {
            //        println!("Correct!");
            //        break;
            //    }
            //    _ => println!("Wrong."),
            //};
        }
        println!("check loop ends here...");
    }
    println!("Main loop ends here...");
}

// TODO:  make a new function or menu to change the operator and the s_num and e_num
// check_answer()
