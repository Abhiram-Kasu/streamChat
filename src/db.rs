use serde::Serialize;

#[derive(Debug)]
pub struct UserNotFound;
#[derive(Debug)]
pub struct UserAlreadyExists;
pub trait DB<T, Tid>: Default {
    fn add_user(&mut self, username: &str) -> Result<Tid, UserAlreadyExists>;
    fn list_users(&self) -> Vec<T>;
    fn remove_user(&mut self, id: Tid) -> Result<(), UserNotFound>;
}

pub struct InMemoryDb<TUser> {
    map: Vec<TUser>,
}

impl Default for InMemoryDb<User> {
    fn default() -> Self {
        Self {
            map: Default::default(),
        }
    }
}

impl DB<User, u64> for InMemoryDb<User> {
    fn add_user(&mut self, username: &str) -> Result<u64, UserAlreadyExists> {
        if self.map.iter().filter(|u| u.name == username).count() > 0 {
            Err(UserAlreadyExists)
        } else {
            let id = self.map.len() as u64;
            let user = User {
                id: id.clone(),
                name: username.into(),
            };

            self.map.push(user);
            Ok(id)
        }
    }

    fn list_users(&self) -> Vec<User> {
        self.map.clone()
    }

    fn remove_user(&mut self, id: u64) -> Result<(), UserNotFound> {
        match self.map.iter().find(|u| u.id == id) {
            Some(_) => {
                self.map.retain(|u| u.id != id);
                Ok(())
            }
            None => Err(UserNotFound),
        }
    }
}
#[derive(Clone, Serialize)]
pub struct User {
    id: u64,
    pub name: String,
}

impl User {
    pub fn from_username(str: String) -> Self {
        Self { id: 0, name: str }
    }
}
