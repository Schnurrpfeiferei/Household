//! Houses (#257). A new person gets the starter furniture and a furnished
//! room. Every layout is checked against the catalog and what the person
//! owns; crafting takes the recipe's items from the pocket.

use std::collections::HashMap;

use crate::house::{
    DEFAULT_FLOOR, DEFAULT_WALLPAPER, FLOORS, PIECES, Placement, ROOM, WALLPAPERS, fits, piece_def,
};
use crate::protocol::UserId;
use crate::protocol::house::{
    CatalogPiece, CraftRequest, CraftResponse, HouseLayout, HouseResponse, OwnedPiece, Placed,
    VisitResponse,
};
use crate::protocol::world::PocketItem;
use crate::repositories::StoreError;

use super::quest::today;
use super::{HouseholdService, Result, ServiceError};

/// The room a new person moves into.
pub fn starter_layout() -> HouseLayout {
    let placed = |piece: &str, x, z, turn| Placed {
        piece: piece.to_owned(),
        x,
        z,
        turn,
    };
    HouseLayout {
        wallpaper: DEFAULT_WALLPAPER.to_owned(),
        floor: DEFAULT_FLOOR.to_owned(),
        pieces: vec![
            placed("bed_single", 0, 0, 0),
            placed("workbench", 5, 0, 0),
            placed("lamp_floor", 7, 0, 0),
            placed("rug_round", 3, 3, 0),
            placed("table_round", 3, 4, 0),
            placed("chair", 5, 4, 0),
            placed("chair", 2, 4, 0),
        ],
    }
}

pub(super) fn starter_owned() -> Vec<(String, u32)> {
    PIECES
        .iter()
        .filter(|p| p.starter > 0)
        .map(|p| (p.key.to_owned(), p.starter))
        .collect()
}

fn catalog() -> Vec<CatalogPiece> {
    PIECES
        .iter()
        .map(|p| CatalogPiece {
            key: p.key.to_owned(),
            width: p.width,
            depth: p.depth,
            rug: p.rug,
            recipe: p
                .recipe
                .iter()
                .map(|(item, count)| PocketItem {
                    item: (*item).to_owned(),
                    count: *count,
                })
                .collect(),
        })
        .collect()
}

/// Whether `layout` fits the room and uses only what `owned` holds.
fn valid(layout: &HouseLayout, owned: &[(String, u32)]) -> bool {
    if !WALLPAPERS.contains(&layout.wallpaper.as_str()) || !FLOORS.contains(&layout.floor.as_str())
    {
        return false;
    }
    let placements: Vec<Placement<'_>> = layout
        .pieces
        .iter()
        .map(|p| Placement {
            piece: &p.piece,
            x: p.x,
            z: p.z,
            turn: p.turn,
        })
        .collect();
    if !fits(&placements) {
        return false;
    }
    let mut used: HashMap<&str, u32> = HashMap::new();
    for p in &layout.pieces {
        *used.entry(p.piece.as_str()).or_default() += 1;
    }
    used.iter().all(|(piece, n)| {
        owned
            .iter()
            .find(|(k, _)| k == piece)
            .is_some_and(|(_, have)| have >= n)
    })
}

impl HouseholdService {
    async fn house_of(&self, user: UserId) -> Result<HouseResponse> {
        let (layout, owned) = self
            .store
            .house(user, &starter_layout(), &starter_owned())
            .await?;
        Ok(HouseResponse {
            room: ROOM,
            layout,
            owned: owned
                .into_iter()
                .map(|(piece, count)| OwnedPiece { piece, count })
                .collect(),
            catalog: catalog(),
            wallpapers: WALLPAPERS.iter().map(|w| (*w).to_owned()).collect(),
            floors: FLOORS.iter().map(|f| (*f).to_owned()).collect(),
        })
    }

    /// The person's house; a new person moves into a furnished room.
    pub async fn house(&self, token: &str) -> Result<HouseResponse> {
        let user = self.authenticate(token).await?;
        self.house_of(user.id).await
    }

    /// Replaces the layout: wallpaper and floor of the lists, every piece inside
    /// the room, none on top of another (except on a rug), and no more of a
    /// piece than the person owns.
    pub async fn set_house(&self, token: &str, layout: HouseLayout) -> Result<HouseResponse> {
        let user = self.authenticate(token).await?;
        let house = self.house_of(user.id).await?;
        let owned: Vec<(String, u32)> = house
            .owned
            .into_iter()
            .map(|o| (o.piece, o.count))
            .collect();
        if !valid(&layout, &owned) {
            return Err(ServiceError::BadRequest);
        }
        self.store.set_house_layout(user.id, &layout).await?;
        self.house_of(user.id).await
    }

    /// Crafts one piece from the pocket's items.
    pub async fn craft(&self, token: &str, request: CraftRequest) -> Result<CraftResponse> {
        let user = self.authenticate(token).await?;
        let def = piece_def(&request.piece).ok_or(ServiceError::BadRequest)?;
        // Make the house (and its starter furniture) first.
        self.house_of(user.id).await?;
        if !self.store.craft(user.id, def.key, def.recipe).await? {
            return Err(ServiceError::NotEnoughMaterials);
        }
        Ok(CraftResponse {
            house: self.house_of(user.id).await?,
            pocket: self.pocket_of(user.id, &today()).await?,
        })
    }

    /// The house of `owner`, for someone who shares a household with them (or themselves).
    pub async fn visit(&self, token: &str, owner: u64) -> Result<VisitResponse> {
        let user = self.authenticate(token).await?;
        let owner = UserId(owner);
        if !self.store.shares_household(user.id, owner).await? {
            return Err(StoreError::NoSuchMember.into());
        }
        let layout = self
            .store
            .house_layout(owner)
            .await?
            .unwrap_or_else(starter_layout);
        Ok(VisitResponse { room: ROOM, layout })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_starter_room_fits_and_uses_the_starter_furniture() {
        assert!(valid(&starter_layout(), &starter_owned()));
    }

    #[test]
    fn a_layout_cannot_use_more_than_is_owned() {
        let mut layout = starter_layout();
        layout.pieces.push(Placed {
            piece: "chair".to_owned(),
            x: 7,
            z: 7,
            turn: 0,
        });
        assert!(!valid(&layout, &starter_owned()));
        let mut colours = starter_layout();
        colours.wallpaper = "gold".to_owned();
        assert!(!valid(&colours, &starter_owned()));
    }
}
