use rand::{thread_rng, Rng};
use std::collections::HashMap;

// Define a struct to represent a user
struct User {
    id: u32,
    username: String,
    password: String,
}

// Implement a method to simulate user login
impl User {
    fn login(&self, username: &str, password: &str) -> bool {
        self.username == username && self.password == password
    }
}

// Define a struct to represent a secure mobile app simulator
struct SecureMobileAppSimulator {
    users: HashMap<u32, User>,
}

// Implement methods for the simulator
impl SecureMobileAppSimulator {
    fn new() -> Self {
        Self {
            users: HashMap::new(),
        }
    }

    fn register_user(&mut self, username: &str, password: &str) -> u32 {
        let id = thread_rng().gen_range(1..100);
        let user = User {
            id,
            username: username.to_string(),
            password: password.to_string(),
        };
        self.users.insert(id, user);
        id
    }

    fn login_user(&self, id: u32, username: &str, password: &str) -> bool {
        if let Some(user) = self.users.get(&id) {
            user.login(username, password)
        } else {
            false
        }
    }
}

// Test case
fn main() {
    let mut simulator = SecureMobileAppSimulator::new();
    let id = simulator.register_user("john_doe", "mysecretpassword");
    println!("User {} registered with id {}", "john_doe", id);
    assert!(simulator.login_user(id, "john_doe", "mysecretpassword"));
    assert!(!simulator.login_user(id, "jane_doe", "mysecretpassword"));
}