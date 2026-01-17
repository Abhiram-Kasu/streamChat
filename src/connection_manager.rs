use std::collections::{HashMap, HashSet};

use tokio::sync::Mutex;

type PartyID = u64;
type ConnectionID = u64;
pub struct ConnectionManager {
    map: Mutex<HashMap<PartyID, Mutex<HashSet<ConnectionID>>>>,
}

impl Default for ConnectionManager {
    fn default() -> Self {
        Self {
            map: Default::default(),
        }
    }
}

struct CreatePartyError;

enum AddToPartyError {
    PartyDoesentExist,
    ConnectionAlreadyAdded,
}

impl ConnectionManager {
    pub fn new() -> Self {
        Self {
            map: Default::default(),
        }
    }
    pub async fn create_party(&mut self, party_id: PartyID) -> Result<(), CreatePartyError> {
        let mut map = self.map.lock().await;
        if let Some(_) = map.get(&party_id) {
            Err(CreatePartyError {})
        } else {
            map.insert(party_id, Mutex::new(HashSet::new()));
            Ok(())
        }
    }

    pub async fn add_to_party(
        &mut self,
        party_id: PartyID,
        connection_id: ConnectionID,
    ) -> Result<(), AddToPartyError> {
        let mut map = self.map.lock().await;
        match map.get_mut(&party_id) {
            Some(ref set) => {
                let mut set = set.lock().await;
                if set.contains(&connection_id) {
                    Err(AddToPartyError::ConnectionAlreadyAdded)
                } else {
                    set.insert(connection_id);
                    Ok(())
                }
            }
            None => Err(AddToPartyError::PartyDoesentExist),
        }
    }
}
