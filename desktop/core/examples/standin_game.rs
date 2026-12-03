//! A stand-in game for the checks under Wine: a program of Games and apps that runs until it is
//! ended, as a game does.
fn main() {
    loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
    }
}
