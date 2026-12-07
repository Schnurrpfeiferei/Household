//! The avatar: the base look, the equipment a person owns and what they wear.
//! The catalog says what exists; every value a client sends is checked against
//! it, and a client can grant itself nothing.

use crate::protocol::avatar::{
    AvatarLook, AvatarResponse, EquipmentItem, LookOptions, SetWornRequest, Worn,
};
use crate::quests::{CATALOG, Catalog, LookCatalog};
use crate::repositories::OwnedItem;

use super::quest::today;
use super::{HouseholdService, Result, ServiceError};

fn options(looks: &LookCatalog) -> LookOptions {
    let own = |keys: &[&str]| keys.iter().map(|k| (*k).to_owned()).collect();
    LookOptions {
        skin: own(looks.skin),
        hair_style: own(looks.hair_style),
        hair_color: own(looks.hair_color),
        face: own(looks.face),
    }
}

/// The look of a person who has not chosen: the first option of each.
fn default_look(looks: &LookCatalog) -> AvatarLook {
    let first = |keys: &[&str]| keys.first().copied().unwrap_or_default().to_owned();
    AvatarLook {
        skin: first(looks.skin),
        hair_style: first(looks.hair_style),
        hair_color: first(looks.hair_color),
        face: first(looks.face),
    }
}

/// Whether every part of `look` is one of the catalog's options.
fn valid_look(looks: &LookCatalog, look: &AvatarLook) -> bool {
    looks.skin.contains(&look.skin.as_str())
        && looks.hair_style.contains(&look.hair_style.as_str())
        && looks.hair_color.contains(&look.hair_color.as_str())
        && looks.face.contains(&look.face.as_str())
}

/// The equipment a page lists on `day`: what can be found now and what the
/// person owns, with how many they have (0 when none).
fn equipment(catalog: &Catalog, day: &str, owned: Vec<OwnedItem>) -> Vec<EquipmentItem> {
    let keys: Vec<String> = owned.iter().map(|o| o.key.clone()).collect();
    catalog
        .equipment_collection(day, &keys)
        .map(|def| {
            let mine = owned.iter().find(|o| o.key == def.key);
            EquipmentItem {
                key: def.key.to_owned(),
                slot: def.slot,
                rarity: def.rarity,
                season: def.season.map(str::to_owned),
                count: mine.map_or(0, |o| o.count),
                first_at_ms: mine.map(|o| o.first_at_ms),
            }
        })
        .collect()
}

impl HouseholdService {
    async fn avatar_of(&self, user: crate::protocol::UserId) -> Result<AvatarResponse> {
        let (look, worn) = self
            .store
            .avatar(user, &default_look(&CATALOG.looks))
            .await?;
        let owned = self.store.owned_equipment(user).await?;
        // What is worn that the catalog no longer has cannot be drawn, so it is
        // left out; the person still owns it.
        let worn: Vec<Worn> = worn
            .into_iter()
            .filter(|w| CATALOG.item(&w.item).is_some_and(|d| d.slot == w.slot))
            .collect();
        Ok(AvatarResponse {
            look,
            options: options(&CATALOG.looks),
            worn,
            equipment: equipment(&CATALOG, &today(), owned),
        })
    }

    /// The avatar of the person: a new person gets the default look.
    pub async fn avatar(&self, token: &str) -> Result<AvatarResponse> {
        let user = self.authenticate(token).await?;
        self.avatar_of(user.id).await
    }

    /// Sets the base look. Every part must be an option of the catalog.
    pub async fn set_avatar_look(&self, token: &str, look: AvatarLook) -> Result<AvatarResponse> {
        let user = self.authenticate(token).await?;
        if !valid_look(&CATALOG.looks, &look) {
            return Err(ServiceError::BadRequest);
        }
        self.store.set_look(user.id, &look).await?;
        self.avatar_of(user.id).await
    }

    /// Puts an item on, or takes the slot's item off. The item must be owned
    /// and fit the slot; it replaces what was in the slot.
    pub async fn set_avatar_worn(
        &self,
        token: &str,
        request: SetWornRequest,
    ) -> Result<AvatarResponse> {
        let user = self.authenticate(token).await?;
        if let Some(key) = request.item.as_deref() {
            // An item that does not exist is one nobody owns.
            let def = CATALOG
                .item(key)
                .ok_or(crate::repositories::StoreError::NoSuchEquipment)?;
            if def.slot != request.slot {
                return Err(ServiceError::BadRequest);
            }
        }
        self.store
            .set_worn(user.id, request.slot, request.item.as_deref())
            .await?;
        self.avatar_of(user.id).await
    }
}
