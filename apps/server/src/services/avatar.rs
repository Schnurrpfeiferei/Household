//! The avatar: the free colours, the clothes a person unlocked and what they
//! wear. The catalog says what exists; every value a client sends is checked
//! against it, and a client can grant itself nothing.

use crate::protocol::avatar::{
    AvatarLook, AvatarResponse, LookOptions, SetWornRequest, Slot, WardrobeItem, Worn,
};
use crate::quests::{CATALOG, Catalog, LookCatalog};
use crate::repositories::{StoreError, UnlockedItem};

use super::quest::today;
use super::{HouseholdService, Result, ServiceError};

/// What a new person wears: the plain T-shirt, jeans, sneakers and the short
/// hair style, all owned from the start.
pub const STARTER_OUTFIT: [(Slot, &str); 4] = [
    (Slot::Hair, "hair_short"),
    (Slot::Top, "top_plain_tshirt"),
    (Slot::Bottom, "bottom_jeans"),
    (Slot::Shoes, "shoes_sneakers"),
];

fn options(looks: &LookCatalog) -> LookOptions {
    let own = |keys: &[&str]| keys.iter().map(|k| (*k).to_owned()).collect();
    LookOptions {
        skin: own(looks.skin),
        hair_color: own(looks.hair_color),
        underwear_color: own(looks.underwear_color),
    }
}

/// The look of a person who has not chosen.
fn default_look(looks: &LookCatalog) -> AvatarLook {
    AvatarLook {
        skin: looks.default_skin.to_owned(),
        hair_color: looks.default_hair_color.to_owned(),
        underwear_color: looks.default_underwear_color.to_owned(),
    }
}

fn starter_outfit() -> Vec<Worn> {
    STARTER_OUTFIT
        .iter()
        .map(|(slot, item)| Worn {
            slot: *slot,
            item: (*item).to_owned(),
        })
        .collect()
}

/// Whether all three colours are options of the catalog. Colours are always free:
/// there is no ownership to check.
fn valid_look(looks: &LookCatalog, look: &AvatarLook) -> bool {
    looks.skin.contains(&look.skin.as_str())
        && looks.hair_color.contains(&look.hair_color.as_str())
        && looks
            .underwear_color
            .contains(&look.underwear_color.as_str())
}

/// The wardrobe a page lists on `day`: every item that can be found now or
/// that the person owns, with whether they have it. Default items are owned
/// without a row.
fn wardrobe(catalog: &Catalog, day: &str, unlocked: &[UnlockedItem]) -> Vec<WardrobeItem> {
    let keys: Vec<String> = unlocked.iter().map(|o| o.key.clone()).collect();
    catalog
        .wardrobe_listing(day, &keys)
        .map(|def| {
            let mine = unlocked.iter().find(|o| o.key == def.key);
            WardrobeItem {
                key: def.key.to_owned(),
                slot: def.slot,
                rarity: def.rarity,
                season: def.season.map(str::to_owned),
                default_unlocked: def.default_unlocked,
                owned: def.default_unlocked || mine.is_some(),
                first_at_ms: mine.map(|o| o.first_at_ms),
            }
        })
        .collect()
}

impl HouseholdService {
    async fn avatar_of(&self, user: crate::protocol::UserId) -> Result<AvatarResponse> {
        let (look, worn) = self
            .store
            .avatar(user, &default_look(&CATALOG.looks), &starter_outfit())
            .await?;
        let unlocked = self.store.unlocked_items(user).await?;
        // What is worn that the catalog no longer has cannot be drawn, so it is
        // left out.
        let mut worn: Vec<Worn> = worn
            .into_iter()
            .filter(|w| CATALOG.item(&w.item).is_some_and(|d| d.slot == w.slot))
            .collect();
        worn.sort_by_key(|w| w.slot);
        Ok(AvatarResponse {
            look,
            options: options(&CATALOG.looks),
            worn,
            items: wardrobe(&CATALOG, &today(), &unlocked),
        })
    }

    /// The avatar of the person: a new person gets the default colours and the
    /// starter outfit.
    pub async fn avatar(&self, token: &str) -> Result<AvatarResponse> {
        let user = self.authenticate(token).await?;
        self.avatar_of(user.id).await
    }

    /// Sets the free colours. Each must be an option of the catalog. A client
    /// that does not know the underwear sends none: that keeps the colour the
    /// person has.
    pub async fn set_avatar_look(&self, token: &str, look: AvatarLook) -> Result<AvatarResponse> {
        let user = self.authenticate(token).await?;
        let mut look = look;
        if look.underwear_color.is_empty() {
            look.underwear_color = self.avatar_of(user.id).await?.look.underwear_color;
        }
        if !valid_look(&CATALOG.looks, &look) {
            return Err(ServiceError::BadRequest);
        }
        self.store.set_look(user.id, &look).await?;
        self.avatar_of(user.id).await
    }

    /// Puts an item on, or takes the slot's item off (shoes only). The item
    /// must be unlocked and fit the slot; it replaces what was in the slot.
    pub async fn set_avatar_worn(
        &self,
        token: &str,
        request: SetWornRequest,
    ) -> Result<AvatarResponse> {
        let user = self.authenticate(token).await?;
        match request.item.as_deref() {
            None if !request.slot.may_be_empty() => return Err(ServiceError::BadRequest),
            None => {}
            Some(key) => {
                // An item that does not exist is one nobody owns; faces are
                // not in the catalog.
                let def = CATALOG.item(key).ok_or(StoreError::NoSuchEquipment)?;
                if def.slot != request.slot {
                    return Err(ServiceError::BadRequest);
                }
                if !def.default_unlocked {
                    let unlocked = self.store.unlocked_items(user.id).await?;
                    if !unlocked.iter().any(|o| o.key == key) {
                        return Err(StoreError::NoSuchEquipment.into());
                    }
                }
            }
        }
        // Make the avatar (and its starter outfit) before changing it.
        self.avatar_of(user.id).await?;
        self.store
            .set_worn(user.id, request.slot, request.item.as_deref())
            .await?;
        self.avatar_of(user.id).await
    }
}
