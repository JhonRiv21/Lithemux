// The modifier flag is let through only as that path: a builder beside it
// is still a builder.
fn run() {
    let _down = NSEventModifierFlags::Command;
    let _ = std::process::Command::new("sh").spawn();
}
