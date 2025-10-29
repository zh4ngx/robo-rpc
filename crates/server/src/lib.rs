mod bindings {
    use crate::Handler;

    wit_bindgen::generate!({
        world: "server",
        path: "../../wit",
        with: {
            "robo:turtle/sensor": generate,
        }
    });
    export!(Handler);
}

struct Handler;

impl bindings::exports::robo::turtle::sensor::Guest for Handler {
    fn greet(name: String) -> String {
        format!("hello, {name}!")
    }
    fn read_distance() -> f32 {
        10.0
    }
}
