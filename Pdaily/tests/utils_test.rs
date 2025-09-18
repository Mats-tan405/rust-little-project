use core::num;

use Pdaily::utils::format::{counter::Counter, timestamp::format_timestamp};



#[test]
fn test_format_timestamp() {
    let filename = format_timestamp("%Y%m%d%H%M%S_001");
    println!("{}",filename);
}

#[test]
fn test_counter() {
    let mut counter = match Counter::new("./app.ini") {
        Ok(number) => {number},
        Err(error) => { panic!() }
    };
    let number = counter.increase();
    println!("{}",number);
}