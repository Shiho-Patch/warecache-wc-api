use reqwest;
use crate::api::config;
use crate::api::auth;
use serde::{Serialize, Deserialize};


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum UserRole {
    GuestRole,
    DefaultRole,
    AdminRole,
    NumRoles,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct User {
    pub username: String,
    pub first_name: String,
    pub last_name: String,
    pub email: String,
    pub role: UserRole,
}

impl PartialOrd for User {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for User {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.username.cmp(&other.username)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChangePassword {
    pub old_password: String,
    pub new_password: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NewUser {
    pub username: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub passwd: String,
    pub role: UserRole,
}


pub fn new( config: &config::Config, token: &auth::AuthToken, user: &NewUser ) -> Result<User, String> {
    let uri = config.get_uri("users");
    let client = reqwest::blocking::Client::new();
    match client.post(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<NewUser>(user)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::CREATED => {
                    match response.json::<User>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to create users")),
                reqwest::StatusCode::CONFLICT => Err(String::from("User already exists")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get( config: &config::Config, token: &auth::AuthToken, username: &str ) -> Result<User, String> {
    let api_call = format!("users/{}", username);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<User>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to access user")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("User does not exist")),
                e => Err(format!("Unexpected error response from server: {}", e)),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn update_role( config: &config::Config, token: &auth::AuthToken, username: &str, role: i32 ) -> Result<(), String> {
    let api_call = format!("users/{}/role", username);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.put(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<i32>(&role)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to update user roles")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("User does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn get_all( config: &config::Config, token: &auth::AuthToken ) -> Result<Vec<User>, String> {
    let uri = config.get_uri("users");
    let client = reqwest::blocking::Client::new();
    match client.get(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => {
                    match response.json::<Vec<User>>() {
                        Ok(v) => Ok(v),
                        Err(e) => Err(format!("Error parsing json: {:?}", e)),
                    }
                },
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to list users")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn edit( config: &config::Config, token: &auth::AuthToken, username: &str, user: &User ) -> Result<(), String> {
    let api_call = format!("users/{}", username);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    match client.put(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<User>(user)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Client user is not allowed to edit users")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("User does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}

pub fn change_password( config: &config::Config, token: &auth::AuthToken, username: &str, old_pw: &str, new_pw: &str ) -> Result<(), String> {
    let api_call = format!("users/{}/passwd", username);
    let uri = config.get_uri(&api_call);
    let client = reqwest::blocking::Client::new();
    let body = ChangePassword {
        old_password: old_pw.to_string(),
        new_password: new_pw.to_string(),
    };
    match client.put(uri)
        .header(reqwest::header::AUTHORIZATION, format!("Bearer {}", token.bearer()))
        .json::<ChangePassword>(&body)
        .send() {
        Ok(response) => {
            match response.status() {
                reqwest::StatusCode::OK => Ok(()),
                reqwest::StatusCode::BAD_REQUEST => Err(String::from("Client sent incorrect data")),
                reqwest::StatusCode::FORBIDDEN => Err(String::from("Old password is incorrect")),
                reqwest::StatusCode::NOT_FOUND => Err(String::from("User does not exist")),
                _ => Err(String::from("Unexpected error response from server")),
            }
        },
        Err(e) => Err(format!("Error with connecting to server: {}", e)),
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_ord_sorts_by_username() {
        let alice = User { username: "alice".into(), first_name: "A".into(), last_name: "A".into(), email: "a@a".into(), role: UserRole::AdminRole };
        let bob = User { username: "bob".into(), first_name: "B".into(), last_name: "B".into(), email: "b@b".into(), role: UserRole::GuestRole };
        let charlie = User { username: "charlie".into(), first_name: "C".into(), last_name: "C".into(), email: "c@c".into(), role: UserRole::DefaultRole };

        let mut users = vec![charlie.clone(), alice.clone(), bob.clone()];
        users.sort();
        assert_eq!(users[0].username, "alice");
        assert_eq!(users[1].username, "bob");
        assert_eq!(users[2].username, "charlie");
    }

    #[test]
    fn user_role_ord() {
        assert!(UserRole::GuestRole < UserRole::DefaultRole);
        assert!(UserRole::DefaultRole < UserRole::AdminRole);
        assert!(UserRole::AdminRole < UserRole::NumRoles);
    }

    #[test]
    fn user_serialize_deserialize() {
        let user = User {
            username: "admin".into(),
            first_name: "Alice".into(),
            last_name: "Smith".into(),
            email: "alice@example.com".into(),
            role: UserRole::AdminRole,
        };

        let json = serde_json::to_string(&user).unwrap();
        let deser: User = serde_json::from_str(&json).unwrap();
        assert_eq!(user, deser);
    }

    #[test]
    fn user_deserialize_from_server_format() {
        // Simulate what the server sends back
        let json = r#"{
            "username": "testuser",
            "first_name": "Test",
            "last_name": "User",
            "email": "test@example.com",
            "role": "DefaultRole"
        }"#;
        let user: User = serde_json::from_str(json).unwrap();
        assert_eq!(user.username, "testuser");
        assert_eq!(user.role, UserRole::DefaultRole);
    }

    #[test]
    fn user_vec_serialize_deserialize() {
        let users = vec![
            User { username: "a".into(), first_name: "A".into(), last_name: "A".into(), email: "a@a".into(), role: UserRole::AdminRole },
            User { username: "b".into(), first_name: "B".into(), last_name: "B".into(), email: "b@b".into(), role: UserRole::GuestRole },
        ];

        let json = serde_json::to_string(&users).unwrap();
        let deser: Vec<User> = serde_json::from_str(&json).unwrap();
        assert_eq!(users, deser);
    }

    #[test]
    fn change_password_serialize() {
        let cp = ChangePassword {
            old_password: "old123".into(),
            new_password: "new456".into(),
        };

        let json = serde_json::to_string(&cp).unwrap();
        assert!(json.contains("old_password"));
        assert!(json.contains("new_password"));

        let deser: ChangePassword = serde_json::from_str(&json).unwrap();
        assert_eq!(cp, deser);
    }

    #[test]
    fn new_user_serialize() {
        let nu = NewUser {
            username: "newguy".into(),
            email: "new@guy.com".into(),
            first_name: "New".into(),
            last_name: "Guy".into(),
            passwd: "secret".into(),
            role: UserRole::DefaultRole,
        };

        let json = serde_json::to_string(&nu).unwrap();
        assert!(json.contains("\"passwd\""));
        assert!(json.contains("\"DefaultRole\""));
    }
}
