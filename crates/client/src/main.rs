mod bindings {
    wit_bindgen::generate!({
        world: "client",
        path: "../../wit",
        with: {
            "robo:turtle/sensor": generate,
        }
    });
}

fn main() {
    let greeting = bindings::robo::turtle::sensor::greet("demo");
    let distance = bindings::robo::turtle::sensor::read_distance();
    println!("{greeting} - {distance}");
}
