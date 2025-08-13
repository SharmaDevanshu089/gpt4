fn main() {
    let initial_number= 5;
    let mut count_down_number = initial_number;
    if initial_number % 2 == 0{
        println!("{} is Even",initial_number);
    }
    else {
        println!("{} is Odd", initial_number);
    }
    while count_down_number > 0{
        println!("========={}=========\n", count_down_number);
        count_down_number -=1;
        if count_down_number ==0 {
            println!("Almost Done!");
        }
    } 
}