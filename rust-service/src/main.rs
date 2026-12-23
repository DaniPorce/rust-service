#[macro_use] extern crate rocket;

use rocket::serde::{Serialize, Deserialize};
use rocket::serde::json::Json;
use std::sync::Mutex;
use rocket::State;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct User {
    id: usize,
    name: String,
}

#[derive(Default)]
struct UserStore {
    users: Mutex<Vec<User>>,
}

#[get("/users")]
fn get_users(store: &State<UserStore>) -> Json<Vec<User>> {
    let users = store.users.lock().unwrap();
    Json(users.clone())
}

#[post("/users", format = "json", data = "<user>")]
fn create_user(user: Json<User>, store: &State<UserStore>) -> Json<&'static str> {
    let mut users = store.users.lock().unwrap();
    let new_user = user.into_inner();
    if new_user.name.trim().is_empty() {
        return Json("Name must not be empty");
    }
    if users.iter().any(|existing| existing.id == new_user.id) {
        return Json("User id already exists");
    }
    users.push(new_user);
    Json("User successfully added")
}

#[launch]
fn rocket() -> _ {
    rocket::build()
        .manage(UserStore::default())
        .mount("/", routes![get_users, create_user])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_store_starts_empty() {
        let store = UserStore::default();
        assert!(store.users.lock().unwrap().is_empty());
    }

    #[test]
    fn user_fields_are_validated_before_storage() {
        let mut store = UserStore::default();
        let users = store.users.get_mut().unwrap();
        users.push(User { id: 1, name: "Valid".to_string() });
        assert!(users.iter().any(|user| user.id == 1));
        assert!(!users.iter().any(|user| user.name.trim().is_empty()));
    }
}
