// use crate::List2::{Cons2, Nil2};
// use crate::List3::{Cons3, Nil3};

// enum List {
//     Cons(i32, Box<List>),
//     Nil,
// }

// struct MyBox<T>(T);

// impl<T> MyBox<T> {
//     fn new(x: T) -> MyBox<T> {
//         MyBox(x)
//     }
// }

// impl<T> Deref for MyBox<T> {
//     type Target = T;
//     fn deref(&self) -> &Self::Target {
//         &self.0
//     }
// }

// struct CustomSmtPtr {
//     data: String,
// }

// impl Drop for CustomSmtPtr {
//     fn drop(&mut self) {
//         println!("release CustomSmtPtr '{}' !", self.data);
//     }
// }

// enum List2 {
//     Cons2(i32, Rc<List2>),
//     Nil2,
// }

// #[derive(Debug)]
// enum List3 {
//     Cons3(Rc<RefCell<i32>>, Rc<List3>),
//     Nil3,
// }

// use crate::List::{Cons, Nil};
// use std::ops::Deref;
use std::rc::{Rc, Weak};
use std::cell::RefCell;

#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}
// #[derive(Debug)]
// enum List {
//     Cons(i32, RefCell<Rc<List>>),
//     Nil,
// }

// impl List {
//     fn tail(&self) -> Option<&RefCell<Rc<List>>> {
//         match self {
//             Cons(_, item) => Some(item),
//             Nil => None,
//         }
//     }
// }

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    println!("leaf, strong ref = {}, weak ref = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf),);

    {
        let branch = Rc::new(Node {
            value: 5,
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(vec![Rc::clone(&leaf)]),
        });

        *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

        println!("branch, strong ref = {}, weak ref = {}", Rc::strong_count(&branch), Rc::weak_count(&branch),);
        println!("leaf, strong ref = {}, weak ref = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf),);
    }

    println!("parent of leaf {:?}", leaf.parent.borrow().upgrade());
    println!("leaf, strong ref = {}, weak ref = {}", Rc::strong_count(&leaf), Rc::weak_count(&leaf),);
    // let a = Rc::new(Cons(5, RefCell::new(Rc::new(Nil))));

    // println!("a init count = {}", Rc::strong_count(&a));
    // println!("a next item = {:?}", a.tail());

    
    // let b = Rc::new(Cons(10, RefCell::new(Rc::clone(&a))));

    // println!("a after b built, ref count  = {}", Rc::strong_count(&a));
    // println!("b init count = {}", Rc::strong_count(&b));
    // println!("b next item = {:?}", b.tail());

    // if let Some(link) = a.tail() {
    //     *link.borrow_mut() = Rc::clone(&b);
    // }
    
    // println!("b after a changed, ref count  = {}", Rc::strong_count(&b));
    // println!("a after a changed, ref count  = {}", Rc::strong_count(&a));

    // cancel next comment will lead to cycle ref, it would make stack overflow
    // println!("a next = {:?}", a.tail());
    
    // let b = Box::new(5);
    // println!("Hello, world! b = {}", b);

    //let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));

    // let x = 5;
    // let y = MyBox::new(x);

    // assert_eq!(5, x);
    // assert_eq!(5, *y);

    // let c = CustomSmtPtr { data: String::from("my stuff") };
    // let d = CustomSmtPtr { data: String::from("other stuff") };

    // println!("CustomSmtPtr build complete");
    // drop(d);
    // println!("CustomSmtPtr d drop before main ended");

    // let g = Rc::new(Cons2(5, Rc::new(Cons2(10, Rc::new(Nil2)))));
    // let h = Cons2(3, Rc::clone(&g));
    // let i = Cons2(4, Rc::clone(&g));

    // let mut k = 6;
    // let m = &mut k;

    // let value = Rc::new(RefCell::new(5));
    // let p = Rc::new(Cons3(Rc::clone(&value), Rc::new(Nil3)));
    // let q = Cons3(Rc::new(RefCell::new(3)), Rc::clone(&p));
    // let r = Cons3(Rc::new(RefCell::new(4)), Rc::clone(&p));

    // *value.borrow_mut() += 10;

    // println!("after p = {:?}", p);
    // println!("after q = {:?}", q);
    // println!("after r = {:?}", r);
}
