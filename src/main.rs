use std::process::{Command, Output};

fn main() {
    let Output = Command::new("ping")
        .arg("-c")
        .arg("1")
        .arg("8.8.8.8")
        .output()
        .expect("failed");
    println!("{Output:?}");
    /*
    println!("Hello, world!");
    let output = Command::new("arp").arg("-a").output().expect("failed lol");
    if let Ok(output) = String::from_utf8(output.stdout) {
        println!("{output:?}")
    } */
    // maybe detect other network adresses

    // send outgoing ping to network

    // if recieved, print smth

    // send again
}
