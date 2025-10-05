use std::io;

fn main() {
    let needed_points: u32 = 300000; // this is the value for the challenge i need this for
    let mut current_points = String::new();
    let mut career_array: Vec<u32> = Vec::new(); // apparently this is how u do arrays with no set length here
    let mut input = String::new();

    println!(
        "this program will find out how many more careers you have to play in order to finish
the special mission 'Obtain a cumulative Career rating of 300,000 or more.'"
    );
    println!("\nenter the amount of points you have right now: ");

    io::stdin()
        .read_line(&mut current_points)
        .expect("please enter a number.");

    let current_points: u32 = match current_points.trim().parse() {
        Ok(num) => num,
        Err(_) => return,
    };

    println!("enter the amount of career points for your last few playthroughs. type 'done' when finished: ");

    loop {
        input.clear();
        io::stdin().read_line(&mut input).unwrap();
        // cleans out the input from last usage
        let trimmed = input.trim();

        if trimmed.eq_ignore_ascii_case("done") {
            break;
        }
        // checks if the input is "done" regardless of capitalization

        match trimmed.parse::<u32>() {
            Ok(num) => {
                if num == 0 {
                    println!("career score has to be over 0")
                } else {
                    career_array.push(num)
                }
                // this needs to be done to avoid division by zero
                /*  its extremely unlikely if not impossible to get a career score of 0 so
                in theory this should not matter */
            }
            Err(_) => println!("please write a number"),
        }
    }

    if career_array.len() == 0 {
        println!("you need to put in at least 1 career");
        println!("press enter to exit");
        let _ = io::stdin().read_line(&mut String::new());
        return;
    } // prevents the program from running further if the amount of careers inputted is 0

    let career_point_avg: u32 = (career_array.iter().sum::<u32>()) / career_array.len() as u32;

    // the average of something is the total of all measurements divided by their amount
    // here the total is the sum of the array and the amount of values is the vector's length

    let remaining_careers: u32 =
        ((needed_points - current_points) as f64 / career_point_avg as f64).ceil() as u32;

    // for calculating the remaining careers i divide the remaining amount of points by the point average
    // this can give you a floating point number and since you usually dont aim for 1/4th of a career
    // i decided to just round it up to full careers

    println!("you have {remaining_careers} runs left until you reach {needed_points} points.");
    println!(
        "assuming 3 runs per day that means you have {} days left",
        remaining_careers / 3
    ); //the game gives you 3 inheritance borrows a day which gives you a minimum of 3 good runs
    println!("press enter to exit");
    let _ = io::stdin().read_line(&mut String::new());
    // pauses the program closing by waiting for an input so you can actually read what it outputs
}
