use std::thread;
use std::time::Duration;

#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}

#[derive(Debug, PartialEq, Copy, Clone)]
enum ShirtColor {
    Red,
    Blue,
}

struct Inventory {
    shirts: Vec<ShirtColor>,
}

impl Inventory {
    fn giveaway(&self, user_preference: Option<ShirtColor>) -> ShirtColor {
        user_preference.unwrap_or_else(|| self.most_stocked())
    }

    fn most_stocked(&self) -> ShirtColor {
        let mut num_red = 0;
        let mut num_blue = 0;

        for color in &self.shirts {
            match color {
                ShirtColor::Red => num_red += 1,
                ShirtColor::Blue => num_blue += 1,
            }
        }

        if num_red > num_blue {
            ShirtColor::Red
        } else {
            ShirtColor::Blue
        }
    }
}

fn main() {
    let store = Inventory {
        shirts: vec![ShirtColor::Blue, ShirtColor::Red, ShirtColor::Blue],
    };

    let user_pref1 = Some(ShirtColor::Red);
    let giveaway1 = store.giveaway(user_pref1);

    println!("pref {:?}, user gets {:?}", user_pref1.unwrap(), giveaway1);

    
    let user_pref2 = None;
    let giveaway2 = store.giveaway(user_pref2);

    println!("pref {:?}, user gets {:?}", user_pref2, giveaway2);

    let expensive_closure = |num: u32| -> u32 {
        println!("slowly calculating...");
        thread::sleep(Duration::from_secs(1));
        num
    };

    println!("num: {}", expensive_closure(5));

    let add_one_v2 = |x: u32| -> u32 { x + 1 };
    let add_one_v3 = |x| { x + 1.0 };
    let add_one_v4 = |x| x + 1;

    println!("v3: {}", add_one_v3(3.5));
    println!("v4: {}", add_one_v4(1));

    let mut list = vec![1, 2, 3];
    println!("before closure: {:?}", list);

    let mut borrows_mutably = || list.push(7);
    borrows_mutably();
    println!("after closure: {:?}", list);

    thread::spawn(move || {
        list.push(8);
        println!("add from thread: {:?}", list);
    }).join().unwrap();

    let mut list = [
        Rectangle { width: 10, height: 1 },
        Rectangle { width: 3, height: 5 },
        Rectangle { width: 7, height: 12 },
    ];

    list.sort_by_key(|r| r.width);
    println!("{:#?}", list);
    
}
