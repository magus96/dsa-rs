use std::rc::Rc;
use std::cell::RefCell;
use std::str::FromStr;

#[derive(Clone)]
struct Node{
    value: String,
    next: Option<Rc<RefCell<Node>>>
}

impl Node {
    fn new(value: String) -> Rc<RefCell<Node>>{
        Rc::new(RefCell::new(
            Node { value, next: None }
        ))
    }
}

type SingleLink = Option<Rc<RefCell<Node>>>;

struct TransactionLog{
    head: SingleLink,
    tail: SingleLink,
    pub length: u64
}

impl TransactionLog {
    pub fn new_empty() -> Self{
        TransactionLog { head: None, tail: None, length: 0 }
    }

    pub fn append(&mut self, value:String){
        let new = Node::new(value);
        match self.tail.take(){
            Some(old) => old.borrow_mut().next = Some(new.clone()),
            None => self.head = Some(new.clone())
        };
        self.length += 1;
        self.tail = Some(new.clone());
    }

    pub fn pop(&mut self) -> Option<String>{
        self.head.take().map(|head|{
            if let Some(next) = head.borrow_mut().next.take(){
                self.head = Some(next);
            } else {
                self.tail.take();
            }
            self.length -= 1;
            Rc::try_unwrap(head).ok().expect("Something went wrong, panicc").into_inner().value
        })
    }
}

fn main() {
    let mut tlog = TransactionLog::new_empty();
    tlog.append(String::from_str("Yellow insert").unwrap());
    tlog.append(String::from_str("Skibidi insert").unwrap());
    let cmd = tlog.pop().unwrap();
    println!("LAST COMMAND : {}", cmd);
}
