#[derive(Debug)]
struct Point {
    x: u64,
    y: u64,
}

#[derive(Debug)]
enum Message {
    Resize { width: u32, height: u32 },
    Move { p: Point },
    Echo { m: String },
    ChangeColor { r: u32, g: u32, b: u32 },
    Quit,
}

impl Message {
    fn call(&self) {
        println!("{self:?}");
    }
}

fn main() {
    let messages = [
        Message::Resize {
            width: 10,
            height: 30,
        },
        Message::Move {
            p: Point { x: 10, y: 15 },
        },
        Message::Echo {
            m: String::from("hello world"),
        },
        Message::ChangeColor {
            r: 200,
            g: 255,
            b: 255,
        },
        Message::Quit,
    ];

    for message in &messages {
        message.call();
    }
}
